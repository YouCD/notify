use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use std::sync::LazyLock;
use syntect::html::highlighted_html_for_string;
use syntect::parsing::SyntaxSet;
use syntect::highlighting::ThemeSet;

use crate::window::Theme;

static SYNTAX_SET: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
static THEME_SET: LazyLock<ThemeSet> = LazyLock::new(ThemeSet::load_defaults);

pub fn render(md: &str, theme: Theme) -> (String, String, i32) {
    let html_cls = match theme {
        Theme::Auto => String::new(),
        Theme::Light => r#" class="light""#.to_string(),
        Theme::Dark => r#" class="dark""#.to_string(),
    };

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let parser = Parser::new_ext(md, options);
    let events: Vec<Event<'_>> = parser.collect();

    let mut processed: Vec<Event<'_>> = Vec::with_capacity(events.len());
    let mut i = 0;
    while i < events.len() {
        if let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) = &events[i] {
            if !lang.is_empty() {
                let mut code = String::new();
                i += 1;
                while i < events.len() {
                    match &events[i] {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(t) => code.push_str(t),
                        _ => {}
                    }
                    i += 1;
                }
                let highlighted = highlight_code(&code, lang);
                processed.push(Event::Html(highlighted.into()));
                i += 1;
                continue;
            }
        }
        processed.push(events[i].clone());
        i += 1;
    }

    let mut body = String::new();
    pulldown_cmark::html::write_html_fmt(&mut body, processed.into_iter()).unwrap();

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN"{html_cls}>
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<style>
*{{margin:0;padding:0;box-sizing:border-box}}
:root{{
    --md-primary:#6750A4;
    --md-on-surface:#1C1B20;
    --md-on-surface-variant:#49454F;
    --md-surface:#FFFBFF;
    --md-surface-container:#F3EDF7;
    --md-surface-container-high:#EDE6F1;
    --md-outline-variant:#C7C0D0;
}}
@media (prefers-color-scheme:dark){{
    :root{{
        --md-primary:#D0BCFF;
        --md-on-surface:#E6E0E9;
        --md-on-surface-variant:#CAC4D0;
        --md-surface:#1C1B20;
        --md-surface-container:#2B2930;
        --md-surface-container-high:#332F38;
        --md-outline-variant:#49454F;
    }}
}}
:root.light{{
    --md-primary:#6750A4;
    --md-on-surface:#1C1B20;
    --md-on-surface-variant:#49454F;
    --md-surface:#FFFBFF;
    --md-surface-container:#F3EDF7;
    --md-surface-container-high:#EDE6F1;
    --md-outline-variant:#C7C0D0;
}}
:root.dark{{
    --md-primary:#D0BCFF;
    --md-on-surface:#E6E0E9;
    --md-on-surface-variant:#CAC4D0;
    --md-surface:#1C1B20;
    --md-surface-container:#2B2930;
    --md-surface-container-high:#332F38;
    --md-outline-variant:#49454F;
}}
body{{
    font-family:"Noto Sans SC","Roboto",system-ui,-apple-system,sans-serif;
    font-size:14px;line-height:1.428;color:var(--md-on-surface);
    background:var(--md-surface);padding:16px;margin:0;
    max-height:100vh;overflow-y:auto;-webkit-font-smoothing:antialiased;
}}
h1{{font-size:16px;font-weight:600;line-height:1.5;margin:0 0 8px 0;color:var(--md-on-surface);padding-bottom:8px;border-bottom:1px solid var(--md-outline-variant)}}
h2{{font-size:14px;font-weight:600;line-height:1.428;margin:12px 0 4px 0;color:var(--md-on-surface)}}
h3{{font-size:12px;font-weight:600;line-height:1.333;margin:10px 0 2px 0;color:var(--md-on-surface-variant)}}
p{{margin-bottom:8px}}
code{{
    font-family:"Cascadia Code","Fira Code","JetBrains Mono",monospace;
    font-size:12px;background:var(--md-surface-container);
    padding:2px 6px;border-radius:4px;color:var(--md-on-surface);
}}
pre{{
    font-family:"Cascadia Code","Fira Code","JetBrains Mono",monospace;
    font-size:12px;line-height:1.5;
    background:var(--md-surface-container-high);
    border:1px solid var(--md-outline-variant);border-radius:12px;
    padding:12px;margin:8px 0;overflow-x:auto;
}}
pre code{{background:none;padding:0;border-radius:0}}
pre span{{font-family:inherit}}
ul,ol{{margin-bottom:8px;padding-left:20px}}
li{{margin-bottom:4px}}
blockquote{{
    border-left:4px solid var(--md-outline-variant);margin:8px 0;
    padding:4px 12px;background:var(--md-surface-container);
    border-radius:0 12px 12px 0;color:var(--md-on-surface-variant);
}}
hr{{border:none;border-top:1px solid var(--md-outline-variant);margin:12px 0}}
a{{color:var(--md-primary);text-decoration:none}}
a:hover{{text-decoration:underline}}
table{{border-collapse:collapse;width:100%;margin:8px 0;font-size:12px}}
th,td{{border:1px solid var(--md-outline-variant);padding:6px 10px;text-align:left}}
th{{background:var(--md-surface-container);font-weight:600}}
img{{max-width:100%;height:auto;border-radius:12px;margin:8px 0}}
::marker{{color:var(--md-primary)}}
.task-list-item{{list-style:none}}
.task-list-item input[type=checkbox]{{margin:0 4px 0 -18px}}
</style>
</head>
<body>
{body}
</body>
</html>"#,
        body = body
    );

    let est_h = estimate_height(md);

    let path = std::path::Path::new("/tmp")
        .join(format!("notify_{}.html", std::process::id()));
    if let Ok(mut f) = std::fs::File::create(&path) {
        use std::io::Write;
        let _ = f.write_all(html.as_bytes());
    }

    (path.to_string_lossy().to_string(), html, est_h)
}

fn estimate_height(md: &str) -> i32 {
    // 基于 CSS 实际值推算，无需 WebKit 测量
    // body padding 16*2 = 32
    // h1: 41px  h2: 36px  h3: 28px
    // 正文行: 20px (line-height 1.428 * 14px) + 段落 margin 8px
    // 代码块: 18px/行 + 24px padding + 16px margin + 2px border
    // 引用块: 20px/行 + 8px padding + 16px margin
    // 列表项: 20px/行 + 4px margin
    const CONTENT_W: f64 = 388.0; // 420 - 16*2 padding
    let mut h: f64 = 32.0;
    let mut in_code = false;
    let mut code_lines = 0usize;

    for raw in md.lines() {
        let t = raw.trim();
        if in_code {
            if t.starts_with("```") {
                h += 18.0 * code_lines as f64 + 42.0;
                code_lines = 0;
                in_code = false;
            } else {
                code_lines += 1;
            }
            continue;
        }
        if t.starts_with("```") {
            in_code = true;
            continue;
        }
        if t.is_empty() {
            continue;
        }
        if let Some(rest) = t.strip_prefix('#') {
            let level = t.len() - rest.len();
            let base = match level {
                1 => 41.0,
                2 => 36.0,
                _ => 28.0,
            };
            h += base + (wrap_lines(rest.trim(), CONTENT_W) - 1) as f64 * 20.0;
            continue;
        }
        if t.starts_with("---") || t.starts_with("***") || t.starts_with("___") {
            h += 24.0;
            continue;
        }
        if let Some(rest) = t.strip_prefix('>') {
            h += 24.0 + (wrap_lines(rest.trim(), CONTENT_W - 40.0) - 1) as f64 * 20.0;
            continue;
        }
        if t.starts_with('|') {
            h += 34.0;
            continue;
        }
        // 列表项 / 普通段落
        let is_list = t.starts_with('-') || t.starts_with('+') || t.starts_with('*')
            || (t.len() >= 3
                && t.chars().next().map_or(false, |c| c.is_ascii_digit())
                && (t.contains(". ") || t.contains(") ")));
        let content = if is_list {
            let idx = t
                .find(|c: char| c == '.' || c == ')' || c == ' ')
                .map(|i| i + 1)
                .unwrap_or(1);
            t[idx..].trim()
        } else {
            t
        };
        let extra_w = if is_list { 30.0 } else { 0.0 };
        h += 28.0 + (wrap_lines(content, CONTENT_W - extra_w) - 1) as f64 * 20.0;
    }
    if in_code {
        h += 18.0 * code_lines as f64 + 42.0;
    }
    h.clamp(120.0, 700.0) as i32
}

fn wrap_lines(text: &str, width: f64) -> usize {
    if text.is_empty() {
        return 1;
    }
    let mut w = 0.0;
    for c in text.chars() {
        w += if c as u32 >= 0x2E80 { 14.0 } else { 7.0 };
    }
    ((w / width).ceil() as usize).max(1)
}

fn highlight_code(code: &str, lang: &str) -> String {
    let ss = &SYNTAX_SET;
    let syntax = ss
        .find_syntax_by_token(lang)
        .unwrap_or_else(|| ss.find_syntax_plain_text());
    let theme = &THEME_SET.themes["InspiredGitHub"];
    highlighted_html_for_string(code, ss, syntax, theme).unwrap_or_else(|_| {
        let mut out = String::from("<pre><code>");
        out.push_str(&code
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
        );
        out.push_str("</code></pre>");
        out
    })
}
