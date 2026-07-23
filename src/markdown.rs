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
    let lines = md.lines().count() as i32;
    let chars = md.chars().count() as i32;
    let visual_lines = (chars / 35).max(lines).max(1);
    (visual_lines * 22 + 60).clamp(120, 700)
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
