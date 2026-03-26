use ratatui::{
    layout::{Constraint, Layout, Rect},
    prelude::Frame,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
};
use ratatui_command_palette::PaletteState;

pub(crate) fn draw_collapsed(f: &mut Frame<'_>, area: Rect, text: &str) {
    let style = Style::default().fg(Color::Black).bg(Color::LightCyan);
    f.render_widget(Paragraph::new("").style(style), area);
    if text.is_empty() {
        return;
    }
    f.render_widget(Paragraph::new(text).style(style), area);
}

pub(crate) fn draw_expanded(f: &mut Frame<'_>, area: Rect, palette: &PaletteState, hint: &str) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" 命令栏 ");
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .split(inner);

    let input = Paragraph::new(Line::from(vec![
        Span::styled("> ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(palette.query.as_str()),
    ]));
    f.render_widget(input, rows[0]);

    let hint_style = Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::DIM);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(hint, hint_style))),
        rows[1],
    );

    let commands = palette.visible();
    let filtered = palette.filtered_indices();
    if filtered.is_empty() {
        f.render_widget(
            Paragraph::new("没有匹配命令").wrap(Wrap { trim: true }),
            rows[2],
        );
        return;
    }

    let selected = palette.selected_index();
    let visible_rows = rows[2].height as usize;
    let start = selected
        .saturating_sub(visible_rows / 2)
        .min(filtered.len().saturating_sub(visible_rows.max(1)));
    let end = (start + visible_rows.max(1)).min(filtered.len());

    let selected_style = Style::default()
        .bg(Color::Blue)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);

    let mut lines = Vec::new();
    for (i, idx) in filtered.iter().enumerate().skip(start).take(end - start) {
        let cmd = &commands[*idx];
        let category = cmd
            .category
            .as_deref()
            .map(|value| format!("[{}] ", value))
            .unwrap_or_default();
        let desc = cmd
            .description
            .as_deref()
            .map(|value| format!(" - {}", value))
            .unwrap_or_default();
        let shortcut = cmd
            .shortcut
            .as_deref()
            .map(|value| format!("  {}", value))
            .unwrap_or_default();
        let text = format!("{}{}{}{}", category, cmd.name, desc, shortcut);
        if i == selected {
            lines.push(Line::from(Span::styled(
                format!("> {}", text),
                selected_style,
            )));
        } else {
            lines.push(Line::from(format!("  {}", text)));
        }
    }

    f.render_widget(Paragraph::new(Text::from(lines)), rows[2]);
}
