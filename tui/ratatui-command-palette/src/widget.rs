use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{
        Block, BorderType, Borders, Clear, Padding, Paragraph, StatefulWidget, Widget, Wrap,
    },
};

use crate::state::{Command, PaletteState};

pub struct CommandPalette;

impl StatefulWidget for CommandPalette {
    type State = PaletteState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let area = centered_rect(70, 30, area);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 命令面板 ")
            .padding(Padding::new(1, 1, 0, 0));

        Clear.render(area, buf);

        let inner = block.inner(area);
        block.render(area, buf);
        let chunks = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner);

        render_input(chunks[0], buf, &state.query);
        let sep = render_separator(chunks[1], buf);
        render_list(chunks[2], buf, state, &sep);
    }
}

fn render_input(area: Rect, buf: &mut Buffer, query: &str) {
    let hint_style = Style::default().fg(Color::DarkGray);
    let input = Paragraph::new(Text::from(vec![
        Line::from(vec![
            Span::styled("> ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(query),
        ]),
        Line::from(Span::styled(
            "Enter select · Esc close · ↑↓ navigate",
            hint_style,
        )),
    ]))
    .wrap(Wrap { trim: true });
    input.render(area, buf);
}

fn render_separator(area: Rect, buf: &mut Buffer) -> String {
    let width = area.width.saturating_sub(4) as usize;
    let line = format!("  {}  ", "─".repeat(width));
    let style = Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::DIM);
    Paragraph::new(Line::from(Span::styled(&line, style))).render(area, buf);
    line
}

fn render_list(area: Rect, buf: &mut Buffer, state: &PaletteState, sep: &str) {
    let commands = state.visible();
    let filtered = state.filtered_indices();
    let selected = state.selected_index();

    if filtered.is_empty() {
        let style = Style::default().fg(Color::DarkGray);
        Paragraph::new(Line::from(Span::styled("No matches", style))).render(area, buf);
        return;
    }

    let item_height = 2u16;
    let visible = (area.height / item_height) as usize;
    let start = selected
        .saturating_sub(visible / 2)
        .min(filtered.len().saturating_sub(visible));
    let end = (start + visible).min(filtered.len());

    let selected_style = Style::default()
        .bg(Color::LightCyan)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD);
    let sep_style = Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::DIM);

    let mut lines = Vec::new();
    for (i, &idx) in filtered.iter().enumerate().take(end).skip(start) {
        let cmd = &commands[idx];
        let row = format_command(cmd);

        if i == selected {
            lines.push(Line::from(Span::styled(
                format!("▸ {}", row),
                selected_style,
            )));
        } else {
            lines.push(Line::from(Span::raw(format!("  {}", row))));
        }

        if i < filtered.len() - 1 {
            lines.push(Line::from(Span::styled(sep, sep_style)));
        }
    }

    Paragraph::new(Text::from(lines)).render(area, buf);
}

fn format_command(cmd: &Command) -> String {
    let cat_prefix = cmd
        .category
        .map(|c| format!("[{}] ", c))
        .unwrap_or_default();
    let desc_suffix = cmd
        .description
        .map(|d| format!(" — {}", d))
        .unwrap_or_default();
    let shortcut_suffix = cmd.shortcut.map(|s| format!("  {}", s)).unwrap_or_default();
    format!(
        "{}{}{}{}",
        cat_prefix, cmd.name, desc_suffix, shortcut_suffix
    )
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(r)[1];

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(popup)[1]
}
