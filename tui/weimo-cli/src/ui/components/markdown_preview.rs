use ratatui::{
    layout::Rect,
    prelude::Frame,
    style::Style,
    text::Text,
    widgets::{Block, BorderType, Borders, Padding, Paragraph, Wrap},
};
use unicode_width::UnicodeWidthStr;

pub(crate) struct PreviewTextMetrics {
    pub total_rows: u16,
}

pub(crate) struct DrawArgs<'a> {
    pub title: &'a str,
    pub footer: Option<&'a str>,
    pub border_style: Style,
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
        Some(md) => wrapped_lines_for_text(&ratatui_md::render(md), inner_width),
        None => wrapped_lines_for_str(empty_hint, inner_width),
    };
    let total_rows = (total_rows_usize.min(u16::MAX as usize)) as u16;
    PreviewTextMetrics { total_rows }
}

pub(crate) fn visible_rows(area: Rect, padding: u16) -> u16 {
    area.height.saturating_sub(2 + padding * 2)
}

pub(crate) fn draw(f: &mut Frame<'_>, area: Rect, args: DrawArgs<'_>) {
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(args.border_style)
        .padding(Padding::uniform(args.padding))
        .title(args.title);
    if let Some(footer) = args.footer {
        block = block.title_bottom(footer);
    }
    let preview = if let Some(md) = args.markdown {
        Paragraph::new(ratatui_md::render(md))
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
