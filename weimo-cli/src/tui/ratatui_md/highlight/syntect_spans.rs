use ratatui::style::{Color, Modifier};
use syntect::{easy::HighlightLines, highlighting::FontStyle};

use crate::tui::ratatui_md::style::patch::{StylePatch, StyledSpan};

pub(crate) fn syntect_style_to_patch(style: syntect::highlighting::Style) -> StylePatch {
    let fg = style.foreground;
    let mut add_modifier = Modifier::empty();
    if style.font_style.contains(FontStyle::BOLD) {
        add_modifier |= Modifier::BOLD;
    }
    if style.font_style.contains(FontStyle::ITALIC) {
        add_modifier |= Modifier::ITALIC;
    }
    if style.font_style.contains(FontStyle::UNDERLINE) {
        add_modifier |= Modifier::UNDERLINED;
    }
    StylePatch {
        fg: Some(Color::Rgb(fg.r, fg.g, fg.b)),
        bg: None,
        add_modifier,
        sub_modifier: Modifier::empty(),
    }
}

pub(crate) fn syntect_highlight_line_to_spans(
    highlighter: &mut HighlightLines<'_>,
    line: &str,
) -> Vec<StyledSpan> {
    let Ok(regions) =
        highlighter.highlight_line(line, crate::tui::ratatui_md::syntect_support::syntax_set())
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut offset = 0usize;
    for (style, part) in regions {
        let start = offset;
        offset += part.len();
        let end = offset.min(line.len());
        if start < end {
            out.push(StyledSpan {
                start_byte: start,
                end_byte: end,
                patch: syntect_style_to_patch(style),
            });
        }
        if offset >= line.len() {
            break;
        }
    }
    out
}
