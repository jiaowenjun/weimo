use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
};
use unicode_width::UnicodeWidthStr;

use crate::config::UiConfig;
use crate::ui::vm::RegisterVm;

pub(crate) fn draw(
    f: &mut Frame<'_>,
    vm: RegisterVm<'_>,
    overlay_active: bool,
    area: Rect,
    ui: &UiConfig,
) {
    let size = area;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(ui.register.title_height),
            Constraint::Length(ui.register.form_height),
            Constraint::Min(0),
        ])
        .split(size);

    let title = Paragraph::new("Weimo TUI").block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 注册 "),
    );
    f.render_widget(title, chunks[0]);

    let username_style = if vm.focus == 0 {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    let password_style = if vm.focus == 1 {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    let nickname_style = if vm.focus == 2 {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    let masked = "*".repeat(vm.password_len);

    let form_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" 输入 ");
    let form_inner = form_block.inner(chunks[1]);
    let form = Paragraph::new(Text::from(vec![
        Line::from(vec![
            Span::raw("用户名: "),
            Span::styled(vm.username, username_style),
        ]),
        Line::from(vec![
            Span::raw("密码  : "),
            Span::styled(masked, password_style),
        ]),
        Line::from(vec![
            Span::raw("昵称  : "),
            Span::styled(vm.nickname, nickname_style),
        ]),
        Line::from(""),
    ]))
    .block(form_block);
    f.render_widget(form, chunks[1]);

    if !overlay_active {
        let (x, y) = match vm.focus {
            0 => ("用户名: ".width() + vm.username.width(), 0u16),
            1 => (
                "密码  : ".width() + "*".repeat(vm.password_len).width(),
                1u16,
            ),
            _ => ("昵称  : ".width() + vm.nickname.width(), 2u16),
        };
        let x = form_inner
            .x
            .saturating_add(x as u16)
            .min(form_inner.x + form_inner.width.saturating_sub(1));
        let y = form_inner
            .y
            .saturating_add(y)
            .min(form_inner.y + form_inner.height.saturating_sub(1));
        f.set_cursor_position((x, y));
    }

    let status = Paragraph::new(vm.status)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" 状态 "),
        )
        .wrap(Wrap { trim: true });
    f.render_widget(status, chunks[2]);
}
