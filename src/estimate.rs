//! 窗口高度估算：基于 Markdown 源文本推算渲染高度，
//! 供 LayerShell 窗口创建时设定初始尺寸（内容超出时回退滚动）。
//! 数值与 zorite-markdown 的默认排版（text_size 15px、line_height 1.45）对齐。

/// 估算 Markdown 渲染高度（像素），clamp 到 [120, 700]
pub fn estimate_height(md: &str) -> i32 {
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

/// 按字符宽度估算折行数（CJK 全宽 14px / ASCII 7px）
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