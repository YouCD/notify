use gtk::prelude::*;
use gtk::{gdk, glib};
use javascriptcore::ValueExt;
use webkit2gtk::WebViewExt;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::Receiver;

pub struct Notification {
    pub title: String,
    pub html: String,
    pub est_h: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Auto,
    Light,
    Dark,
}

static OFFSET: AtomicI32 = AtomicI32::new(80);

const W: i32 = 420;
const MIN_H: i32 = 120;
const MAX_H: i32 = 700;
const TITLE_BAR_H: i32 = 44;
const MARGIN: i32 = 20;

pub fn run(rx: Receiver<Notification>, dismiss_secs: u64, theme: Theme) {
    gtk::init().unwrap();

    apply_global_css();

    glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
        while let Ok(notif) = rx.try_recv() {
            create_window(&notif.title, &notif.html, notif.est_h, dismiss_secs, theme);
        }
        glib::ControlFlow::Continue
    });

    gtk::main();
}

fn create_window(title: &str, html: &str, est_h: i32, dismiss_secs: u64, theme: Theme) {
    let (is_dark, theme_class) = match theme {
        Theme::Auto => {
            let d = gtk::Settings::default()
                .map(|s| s.is_gtk_application_prefer_dark_theme())
                .unwrap_or(false);
            (d, if d { "dark" } else { "light" })
        }
        Theme::Light => (false, "light"),
        Theme::Dark => (true, "dark"),
    };
    let title_color = if is_dark { "#E6E0E9" } else { "#1C1B20" };

    let init_h = est_h;
    let y = OFFSET.fetch_add(MAX_H + 20, Ordering::SeqCst);

    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.set_decorated(false);
    win.set_type_hint(gdk::WindowTypeHint::Notification);
    win.set_keep_above(true);
    win.set_default_size(W, init_h);
    win.set_resizable(true);
    win.set_title(title);
    win.style_context().add_class("notify-win");
    win.style_context().add_class(theme_class);

    let (x_pos, y_pos) = if let Some(display) = gdk::Display::default() {
        if let Some(monitor) = display.primary_monitor() {
            let geo = monitor.geometry();
            let x = geo.width() - W - MARGIN;
            let max_y = geo.height() - MIN_H - 40;
            let y = if y > max_y { 80 } else { y };
            (x, y)
        } else {
            (MARGIN, 80)
        }
    } else {
        (MARGIN, 80)
    };
    win.move_(x_pos, y_pos);

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);

    let title_bar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    title_bar.style_context().add_class("title-bar");

    let drag_win = win.clone();
    title_bar.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    title_bar.connect_button_press_event(move |_, event| {
        if event.button() == 1 {
            let (rx, ry) = event.root();
            drag_win.begin_move_drag(event.button() as i32, rx as i32, ry as i32, event.time());
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });

    let dot = gtk::Label::new(None);
    dot.set_markup(r##"<span foreground="#6750A4" size="small">●</span>"##);
    dot.set_margin_end(8);
    let title_lbl = gtk::Label::new(None);
    title_lbl.set_markup(&format!(
        r##"<span weight="bold" size="medium" foreground="{}">{}</span>"##,
        title_color, escape(title)
    ));
    title_lbl.set_xalign(0.0);
    title_lbl.set_hexpand(true);
    title_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);

    let theme_icon = if is_dark { "☀" } else { "☾" };
    let theme_btn = gtk::Button::with_label(theme_icon);
    theme_btn.style_context().add_class("theme-btn");

    let close_btn = gtk::Button::with_label("✕");
    close_btn.style_context().add_class("close-btn");
    close_btn.connect_clicked(glib::clone!(@weak win => move |_| {
        win.close();
    }));

    title_bar.pack_start(&dot, false, false, 0);
    title_bar.pack_start(&title_lbl, true, true, 0);
    title_bar.pack_end(&close_btn, false, false, 0);
    title_bar.pack_end(&theme_btn, false, false, 0);

    let sw = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .build();
    sw.style_context().add_class("content-area");

    let webview = webkit2gtk::WebView::new();
    {
        let c = if is_dark { (0.11, 0.106, 0.125) } else { (1.0, 0.984, 1.0) };
        webview.set_background_color(&gdk::RGBA::new(c.0, c.1, c.2, 1.0));
    }
    webview.load_html(html, Some("about:blank"));
    webview.set_vexpand(true);
    webview.set_hexpand(true);

    let theme_wv = webview.clone();
    theme_btn.connect_clicked(glib::clone!(@weak win => move |btn| {
        let ctx = win.style_context();
        let is_dark = ctx.has_class("dark");
        if is_dark {
            ctx.remove_class("dark");
            ctx.add_class("light");
            btn.set_label("☾");
        } else {
            ctx.remove_class("light");
            ctx.add_class("dark");
            btn.set_label("☀");
        }
        let _ = theme_wv.run_javascript(
            r#"(function(){
                var h=document.documentElement;
                if(!h.classList.contains('light')&&!h.classList.contains('dark')){
                    var d=window.matchMedia('(prefers-color-scheme: dark)').matches;
                    h.classList.add(d?'light':'dark');
                }else{
                    h.classList.toggle('light');
                    h.classList.toggle('dark');
                }
            })()"#,
            None::<&gtk::gio::Cancellable>,
            |_| {},
        );
    }));

    sw.add(&webview);

    let overlay = gtk::Overlay::new();
    overlay.add(&sw);
    overlay.style_context().add_class("content-area");

    let grip = gtk::EventBox::new();
    grip.set_halign(gtk::Align::End);
    grip.set_valign(gtk::Align::End);
    grip.set_size_request(24, 24);
    grip.style_context().add_class("resize-grip");
    let grip_label = gtk::Label::new(Some("⤡"));
    grip_label.set_margin_end(2);
    grip_label.set_margin_bottom(1);
    grip.add(&grip_label);
    let grip_win = win.clone();
    grip.connect_button_press_event(move |_, event| {
        if event.button() == 1 {
            let (rx, ry) = event.root();
            grip_win.begin_resize_drag(
                gdk::WindowEdge::SouthEast,
                event.button() as i32,
                rx as i32,
                ry as i32,
                event.time(),
            );
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    overlay.add_overlay(&grip);

    vbox.pack_start(&title_bar, false, false, 0);
    vbox.pack_start(&overlay, true, true, 0);

    use std::cell::RefCell;
    use std::rc::Rc;

    win.add(&vbox);

    let dismiss: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));

    if dismiss_secs > 0 {
        let d_enter = Rc::downgrade(&dismiss);
        win.add_events(gdk::EventMask::ENTER_NOTIFY_MASK);
        win.connect_enter_notify_event(move |_, _| {
            if let Some(d) = d_enter.upgrade() {
                if let Some(id) = d.borrow_mut().take() {
                    id.remove();
                }
            }
            glib::Propagation::Proceed
        });

        let d_leave = dismiss.clone();
        let w_leave = win.clone();
        win.add_events(gdk::EventMask::LEAVE_NOTIFY_MASK);
        win.connect_leave_notify_event(move |_, _| {
            let w = w_leave.clone();
            let id = glib::timeout_add_local(
                std::time::Duration::from_secs(dismiss_secs),
                move || {
                    w.close();
                    glib::ControlFlow::Break
                },
            );
            *d_leave.borrow_mut() = Some(id);
            glib::Propagation::Proceed
        });
    }

    vbox.show_all();

    let d_js = if dismiss_secs > 0 { Some(dismiss.clone()) } else { None };
    let d_js2 = d_js.clone();
    let w_show = win.clone();
    let w_show2 = w_show.clone();
    webview.connect_load_changed(glib::clone!(@weak webview, @strong d_js2, @strong w_show2 => move |_, event| {
        if event != webkit2gtk::LoadEvent::Finished {
            return;
        }
        webview.run_javascript(
            "document.body.scrollHeight",
            None::<&gtk::gio::Cancellable>,
            glib::clone!(@strong d_js2, @strong w_show2 => move |result| {
                let h = result
                    .ok()
                    .and_then(|r| r.js_value())
                    .map(|v| v.to_int32())
                    .unwrap_or(0)
                    .clamp(MIN_H as i32, MAX_H as i32);
                let total_h = h + TITLE_BAR_H;
                w_show2.set_default_size(W, total_h);
                w_show2.resize(W, total_h);
                if let Some(ref d) = d_js2 {
                    let w = w_show2.clone();
                    let id = glib::timeout_add_local(
                        std::time::Duration::from_secs(dismiss_secs),
                        move || {
                            w.close();
                            glib::ControlFlow::Break
                        },
                    );
                    *d.borrow_mut() = Some(id);
                }
                w_show2.show_all();
            }),
        );
    }));
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&#34;")
        .replace('\'', "&#39;")
}

fn apply_global_css() {
    let css = r#"
.notify-win { border-radius: 16px; }

.notify-win.light {
    border: 1px solid #C7C0D0;
    background-color: #FFFBFF;
}
.notify-win.dark {
    border: 1px solid #49454F;
    background-color: #1C1B20;
}

.title-bar {
    padding: 8px 16px;
    min-height: 28px;
    border-top-left-radius: 16px;
    border-top-right-radius: 16px;
}
.light .title-bar { background-color: #F3EDF7; }
.dark .title-bar { background-color: #2B2930; }

button.close-btn {
    border: none;
    font-size: 15px;
    font-weight: normal;
    min-width: 28px;
    min-height: 28px;
    padding: 0;
    border-radius: 14px;
}
.light button.close-btn {
    background: rgba(0,0,0,0.04);
    color: #49454F;
}
.dark button.close-btn {
    background: rgba(255,255,255,0.04);
    color: #CAC4D0;
}
.light button.close-btn:hover { background: rgba(0,0,0,0.08); }
.dark button.close-btn:hover { background: rgba(255,255,255,0.08); }

button.theme-btn {
    border: none;
    font-size: 14px;
    font-weight: normal;
    min-width: 28px;
    min-height: 28px;
    padding: 0;
    border-radius: 14px;
    margin-right: 4px;
}
.light button.theme-btn {
    background: rgba(0,0,0,0.04);
    color: #49454F;
}
.dark button.theme-btn {
    background: rgba(255,255,255,0.04);
    color: #CAC4D0;
}
.light button.theme-btn:hover { background: rgba(0,0,0,0.08); }
.dark button.theme-btn:hover { background: rgba(255,255,255,0.08); }

.light .content-area { background-color: #FFFBFF; }
.dark .content-area { background-color: #1C1B20; }

.resize-grip {
    font-size: 12px;
}
.light .resize-grip { color: #C7C0D0; }
.dark .resize-grip { color: #49454F; }
.light .resize-grip:hover {
    background: rgba(0,0,0,0.04);
    color: #49454F;
}
.dark .resize-grip:hover {
    background: rgba(255,255,255,0.04);
    color: #CAC4D0;
}
    "#;
    let provider = gtk::CssProvider::new();
    provider.load_from_data(css.as_bytes()).unwrap();
    let screen = gdk::Screen::default().unwrap();
    gtk::StyleContext::add_provider_for_screen(&screen, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
}