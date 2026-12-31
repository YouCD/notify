//! gpui 通知窗口：LayerShell overlay + zorite-markdown 原生渲染
//!
//! 替代原 GTK3 + WebKit2GTK 实现：无 WebView、无 CSS，
//! Markdown 由 zorite-markdown 直接渲染为 gpui 元素。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::*;
use gpui_platform::application;
use zorite_markdown::{Labels, MarkdownStyle, MarkdownView};

use crate::highlight;

pub struct Notification {
    pub title: String,
    pub source: String,
    pub est_h: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Auto,
    Light,
    Dark,
}

const W: f32 = 420.0;
const MIN_H: f32 = 120.0;
const MAX_H: f32 = 700.0;
const TITLE_BAR_H: f32 = 44.0;

/// 启动 gpui 应用并轮询通知通道
pub fn run(rx: Receiver<Notification>, timeout_secs: u64, theme: Theme) {
    // Explicit：仅 App::quit 才退出。默认的 LastWindowClosed 会在
    // 最后一条通知关闭时把整个守护进程（含 HTTP 服务）带走
    application()
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx: &mut App| {
        cx.spawn(async move |cx| {
            loop {
                match rx.try_recv() {
                    Ok(n) => {
                        cx.update(|cx| open_notification(cx, n, timeout_secs, theme));
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                    Err(_) => {
                        cx.background_executor()
                            .timer(Duration::from_millis(60))
                            .await;
                    }
                }
            }
        })
        .detach();
    });
}

fn open_notification(cx: &mut App, n: Notification, timeout_secs: u64, theme: Theme) {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let idx = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dark = theme == Theme::Dark;

    let h = (n.est_h as f32 + TITLE_BAR_H).clamp(MIN_H + TITLE_BAR_H, MAX_H + TITLE_BAR_H);

    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.0), px(0.0)),
                size(px(W), px(h)),
            ))),
            // LayerShell overlay：平铺合成器（niri/sway 等）上的通知窗口正解；
            // PopUp 会被平铺合成器当成普通窗口平铺
            kind: WindowKind::LayerShell(layer_shell::LayerShellOptions {
                namespace: "notify".into(),
                layer: layer_shell::Layer::Overlay,
                anchor: layer_shell::Anchor::TOP | layer_shell::Anchor::RIGHT,
                // CSS 顺序: top, right, bottom, left；多条通知轻微错开
                margin: Some((
                    px(80.0 + (idx as f32 % 4.0) * 24.0),
                    px(20.0),
                    px(0.0),
                    px(0.0),
                )),
                ..Default::default()
            }),
            window_decorations: Some(WindowDecorations::Client),
            // 圆角窗口：背景透明，由根 div 的 rounded 决定可见区域
            window_background: WindowBackgroundAppearance::Transparent,
            is_resizable: true,
            show: true,
            app_id: Some("notify".into()),
            titlebar: Some(TitlebarOptions {
                title: Some("Notify".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let entity = cx.new(|_| {
                NotifyWindow::new(
                    idx,
                    n.title.clone(),
                    n.source.clone(),
                    dark,
                    timeout_secs,
                )
            });

            // 自动消失监视器：悬停暂停（dismiss_at = None），离开恢复计时
            if timeout_secs > 0 {
                let wh = window.window_handle();
                let weak = entity.downgrade();
                cx.spawn(async move |cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(200))
                            .await;
                        let stop = cx.update(|cx| {
                            let dismiss_at = match weak.update(cx, |this, _| this.dismiss_at) {
                                Ok(d) => d,
                                Err(_) => return true, // 视图已销毁
                            };
                            let Some(d) = dismiss_at else { return false };
                            if Instant::now() < d {
                                return false;
                            }
                            // 注：悬停暂停需要可靠的指针事件；layer-shell 后端上
                            // mouse_position 恒为 (0,0)，暂不启用，到点直接关闭
                            wh.update(cx, |_, window, _| window.remove_window())
                                .is_ok()
                        });
                        if stop {
                            break;
                        }
                    }
                })
                .detach();
            }

            entity
        },
    )
    .detach_and_log_err(cx);
}

struct NotifyWindow {
    id: usize,
    dark: bool,
    title: SharedString,
    source: SharedString,
    /// Some(t) = 到点关闭；None = 不自动消失
    dismiss_at: Option<Instant>,
}

impl NotifyWindow {
    fn new(id: usize, title: String, source: String, dark: bool, timeout_secs: u64) -> Self {
        Self {
            id,
            dark,
            title: title.into(),
            source: source.into(),
            dismiss_at: (timeout_secs > 0)
                .then(|| Instant::now() + Duration::from_secs(timeout_secs)),
        }
    }

    fn markdown_style(&self) -> MarkdownStyle {
        if self.dark {
            MarkdownStyle::default()
        } else {
            MarkdownStyle {
                text_color: rgb(0x1C1B20).into(),
                heading_color: rgb(0x1C1B20).into(),
                link_color: rgb(0x6750A4).into(),
                tag_color: rgb(0x6750A4).into(),
                code_color: rgb(0x1C1B20).into(),
                code_bg: rgb(0xF3EDF7).into(),
                muted_color: rgb(0x49454F).into(),
                rule_color: rgb(0xC7C0D0).into(),
                ..MarkdownStyle::default()
            }
        }
    }
}

impl Render for NotifyWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.dark;
        let bg = if dark { rgb(0x1C1B20) } else { rgb(0xFFFBFF) };
        let bar_bg = if dark { rgb(0x2B2930) } else { rgb(0xF3EDF7) };
        let fg = if dark { rgb(0xE6E0E9) } else { rgb(0x1C1B20) };
        let btn_bg = if dark { rgba(0xFFFFFF0F) } else { rgba(0x0000000D) };
        let btn_hover = if dark { rgba(0xFFFFFF1F) } else { rgba(0x0000001A) };

        let icon_btn = |label: &'static str| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(28.0))
                .rounded_full()
                .bg(btn_bg)
                .text_size(px(14.0))
                .text_color(fg)
                .child(label)
        };

        let root = div()
            .id("root")
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(16.0))
            .border_1()
            .border_color(if dark { rgb(0x49454F) } else { rgb(0xC7C0D0) })
            .overflow_hidden()
            .bg(bg)
            // ===== 标题栏 =====
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .py_2()
                    .rounded_t(px(15.0))
                    .bg(bar_bg)
                    .child(div().text_color(rgb(0x6750A4)).child("●"))
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::BOLD)
                            .text_color(fg)
                            .child(self.title.clone()),
                    )
                    .child(
                        // 复制全文（markdown 源）
                        div()
                            .id("copy-btn")
                            .flex()
                            .items_center()
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded_full()
                            .bg(btn_bg)
                            .cursor_pointer()
                            .hover(|s| s.bg(btn_hover))
                            .text_size(px(12.0))
                            .text_color(fg)
                            .child("复制")
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    this.source.to_string(),
                                ));
                            })),
                    )
                    .child(
                        icon_btn(if dark { "☀" } else { "☾" })
                            .id("theme-toggle")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dark = !this.dark;
                                cx.notify();
                            })),
                    )
                    .child(
                        icon_btn("✕")
                            .id("close-btn")
                            .cursor_pointer()
                            .on_click(cx.listener(|_, _, window, _| {
                                window.remove_window();
                            })),
                    ),
            )
            // ===== 内容区 =====
            .child(
                div()
                    .id("content")
                    .flex_1()
                    .overflow_y_scroll()
                    .px_4()
                    .py_3()
                    .child(
                        MarkdownView::new(format!("notify-{}", self.id), self.source.clone())
                            .style(self.markdown_style())
                            .set_labels(Labels { code_copy: "复制".into() })
                            .on_highlight(highlight::highlighter(dark)),
                    ),
            );

        root
    }
}