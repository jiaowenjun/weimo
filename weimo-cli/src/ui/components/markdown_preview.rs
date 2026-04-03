use ratatui::{
    layout::Rect,
    prelude::Frame,
    text::Text,
    widgets::{Padding, Paragraph, Wrap},
};
use unicode_width::UnicodeWidthStr;

use super::chrome;

pub(crate) struct PreviewTextMetrics {
    pub total_rows: u16,
}

pub(crate) struct DrawArgs<'a> {
    pub title: &'a str,
    pub footer: Option<&'a str>,
    pub focused: bool,
    pub markdown: Option<&'a str>,
    pub empty_hint: &'a str,
    pub scroll: u16,
    pub padding: u16,
}

fn wrapped_lines_for_str(s: &str, inner_width: u16) -> usize {
    let wrap_width = (inner_width.max(1)) as usize;
    s.lines()
        .map(|line| {
            let w = UnicodeWidthStr::width(line);
            w.max(1).div_ceil(wrap_width)
        })
        .sum::<usize>()
        .max(1)
}

fn wrapped_lines_for_text(text: &Text<'_>, inner_width: u16) -> usize {
    let wrap_width = (inner_width.max(1)) as usize;
    text.lines
        .iter()
        .map(|line| {
            let w = line
                .spans
                .iter()
                .map(|s| UnicodeWidthStr::width(s.content.as_ref()))
                .sum::<usize>();
            w.max(1).div_ceil(wrap_width)
        })
        .sum::<usize>()
        .max(1)
}

pub(crate) fn measure(
    area: Rect,
    padding: u16,
    markdown: Option<&str>,
    empty_hint: &str,
) -> PreviewTextMetrics {
    let inner_width = area.width.saturating_sub(2 + padding * 2).max(1);
    let total_rows_usize = match markdown {
        Some(md) => wrapped_lines_for_text(&crate::tui::ratatui_md::render(md), inner_width),
        None => wrapped_lines_for_str(empty_hint, inner_width),
    };
    let total_rows = (total_rows_usize.min(u16::MAX as usize)) as u16;
    PreviewTextMetrics { total_rows }
}

pub(crate) fn visible_rows(area: Rect, padding: u16) -> u16 {
    area.height.saturating_sub(2 + padding * 2)
}

pub(crate) fn draw(f: &mut Frame<'_>, area: Rect, args: DrawArgs<'_>) {
    let mut block = chrome::rounded_block(chrome::title(args.title, args.focused), args.focused)
        .padding(Padding::uniform(args.padding));
    if let Some(footer) = args.footer {
        block = block.title_bottom(footer);
    }
    let preview = if let Some(md) = args.markdown {
        Paragraph::new(crate::tui::ratatui_md::render(md))
            .block(block)
            .scroll((args.scroll, 0))
            .wrap(Wrap { trim: false })
    } else {
        Paragraph::new(args.empty_hint)
            .block(block)
            .wrap(Wrap { trim: true })
    };
    f.render_widget(preview, area);
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect, style::Color};

    use super::{DrawArgs, draw};

    #[test]
    fn draw_highlights_preview_border_and_title_when_focused() {
        let buffer = render_preview(true);

        assert_eq!(buffer[(0, 0)].style().fg, Some(Color::Yellow));
        assert_eq!(cell_style_for_symbol(&buffer, "预").fg, Some(Color::Yellow));
    }

    #[test]
    fn draw_keeps_preview_border_and_title_unfocused_by_default() {
        let buffer = render_preview(false);

        assert_eq!(buffer[(0, 0)].style().fg, Some(Color::Gray));
        assert_eq!(cell_style_for_symbol(&buffer, "预").fg, Some(Color::Gray));
    }

    fn render_preview(focused: bool) -> Buffer {
        let area = Rect::new(0, 0, 24, 8);
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|f| {
                draw(
                    f,
                    area,
                    DrawArgs {
                        title: "预览",
                        footer: None,
                        focused,
                        markdown: Some("hello"),
                        empty_hint: "暂无内容",
                        scroll: 0,
                        padding: 1,
                    },
                );
            })
            .unwrap();

        terminal.backend().buffer().clone()
    }

    fn cell_style_for_symbol(buffer: &Buffer, symbol: &str) -> ratatui::style::Style {
        buffer
            .content()
            .iter()
            .find(|cell| cell.symbol() == symbol)
            .unwrap_or_else(|| panic!("symbol {symbol} not found in buffer"))
            .style()
    }
}
