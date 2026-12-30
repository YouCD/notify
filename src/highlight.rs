//! syntect → zorite-markdown `CodeHighlighter` 适配层
//!
//! zorite 的回调签名：`(language, code) -> Vec<(Range<usize>, HighlightStyle)>`
//! （字节偏移、有序不重叠）。syntect 按行高亮，这里累积行偏移拼成全量区间。

use std::ops::Range;
use std::rc::Rc;
use std::sync::LazyLock;

use gpui::{FontStyle, FontWeight, HighlightStyle, rgb};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle as SynFontStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use zorite_markdown::CodeHighlighter;

static SYNTAX_SET: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
static THEME_SET: LazyLock<ThemeSet> = LazyLock::new(ThemeSet::load_defaults);

/// 构造高亮回调；dark 决定 syntect 主题（浅色 InspiredGitHub / 深色 base16-ocean.dark）
pub fn highlighter(dark: bool) -> CodeHighlighter {
    Rc::new(move |lang: &str, code: &str| {
        let Some(syntax) = SYNTAX_SET.find_syntax_by_token(lang) else {
            return Vec::new();
        };
        let theme_name = if dark { "base16-ocean.dark" } else { "InspiredGitHub" };
        let Some(theme) = THEME_SET.themes.get(theme_name) else {
            return Vec::new();
        };

        let mut hl = HighlightLines::new(syntax, theme);
        let mut out: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
        let mut offset = 0usize;

        // syntect 5.3 的 highlight_line 返回 (Style, 文本切片)；偏移靠累加切片长度
        for line in code.split_inclusive('\n') {
            let mut line_off = 0usize;
            if let Ok(ranges) = hl.highlight_line(line, &SYNTAX_SET) {
                for (style, text) in ranges {
                    if text.is_empty() {
                        continue;
                    }
                    let c = style.foreground;
                    let mut hs = HighlightStyle::default();
                    hs.color =
                        Some(rgb((c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32).into());
                    if style.font_style.contains(SynFontStyle::BOLD) {
                        hs.font_weight = Some(FontWeight::BOLD);
                    }
                    if style.font_style.contains(SynFontStyle::ITALIC) {
                        hs.font_style = Some(FontStyle::Italic);
                    }
                    out.push((offset + line_off..offset + line_off + text.len(), hs));
                    line_off += text.len();
                }
            }
            offset += line.len();
        }
        out
    })
}