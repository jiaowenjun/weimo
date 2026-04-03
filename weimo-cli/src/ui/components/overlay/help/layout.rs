use ratatui::{
    layout::Rect,
    style::Style,
    text::{Line, Span},
};
use unicode_width::UnicodeWidthStr;

use crate::config::UiHelpOverlayConfig;

use super::model::HelpSection;

const HELP_MIN_COLUMN_WIDTH: u16 = 28;

pub(super) fn help_uses_two_columns(
    content_area: Rect,
    cfg: &UiHelpOverlayConfig,
    sections: &[HelpSection],
) -> bool {
    if sections.len() < 2
        || content_area.width < cfg.two_column_min_width
        || content_area.height < cfg.two_column_min_height
    {
        return false;
    }

    let usable_width = content_area.width.saturating_sub(cfg.column_gap_width);
    usable_width / 2 >= HELP_MIN_COLUMN_WIDTH
}

pub(super) fn split_help_sections_balanced(
    sections: Vec<HelpSection>,
) -> (Vec<HelpSection>, Vec<HelpSection>) {
    let mut left: Vec<HelpSection> = Vec::new();
    let mut right: Vec<HelpSection> = Vec::new();
    let mut left_height: usize = 0;
    let mut right_height: usize = 0;

    for section in sections {
        let section_height = estimate_help_section_height(&section) + 1;
        if left_height <= right_height {
            left_height += section_height;
            left.push(section);
        } else {
            right_height += section_height;
            right.push(section);
        }
    }

    (left, right)
}

pub(super) fn render_help_lines(
    sections: Vec<HelpSection>,
    key_style: Style,
    title_style: Style,
    dim_style: Style,
) -> Vec<Line<'static>> {
    let key_col_width = sections
        .iter()
        .flat_map(|section| section.items.iter())
        .map(|item| item.keys.width())
        .max()
        .unwrap_or(0);

    let mut lines: Vec<Line<'static>> = Vec::new();
    for (index, section) in sections.into_iter().enumerate() {
        if index != 0 {
            lines.push(Line::from(""));
        }
        lines.push(Line::from(Span::styled(section.title, title_style)));
        for item in section.items {
            let key_width = item.keys.width();
            let key_padding = " ".repeat(key_col_width.saturating_sub(key_width));
            let key_padded = format!("{}{}", item.keys, key_padding);

            if let Some(first) = item.desc_lines.first() {
                let style = if first.dim {
                    dim_style
                } else {
                    Style::default()
                };
                lines.push(Line::from(vec![
                    Span::styled(key_padded, key_style),
                    Span::raw("  "),
                    Span::styled(first.text.clone(), style),
                ]));
            }
            for segment in item.desc_lines.iter().skip(1) {
                let style = if segment.dim {
                    dim_style
                } else {
                    Style::default()
                };
                lines.push(Line::from(vec![
                    Span::raw(" ".repeat(key_col_width)),
                    Span::raw("  "),
                    Span::styled(segment.text.clone(), style),
                ]));
            }
        }
    }

    lines
}

fn estimate_help_section_height(section: &HelpSection) -> usize {
    let mut height = 1;
    for item in &section.items {
        height += item.desc_lines.len().max(1);
    }
    height
}
