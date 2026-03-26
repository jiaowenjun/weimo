use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::Paragraph,
};
use unicode_width::UnicodeWidthStr;

use crate::config::UiConfig;
use crate::ui::vm::RegisterVm;

use super::chrome;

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

    f.render_widget(
        Paragraph::new(Text::from(vec![
            Line::from(Span::styled(
                "Weimo",
                Style::default().add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled("创建你的记录空间", chrome::muted_style())),
        ]))
        .alignment(Alignment::Center),
        chunks[0],
    );

    let username_style = if vm.focus == 0 {
        chrome::selected_style()
    } else {
        Style::default()
    };
    let password_style = if vm.focus == 1 {
        chrome::selected_style()
    } else {
        Style::default()
    };
    let nickname_style = if vm.focus == 2 {
        chrome::selected_style()
    } else {
        Style::default()
    };
    let masked = "*".repeat(vm.password_len);

    let form_block = chrome::rounded_block(chrome::title("注册", false), false);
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

    let status = Paragraph::new(vm.status.text.as_str())
        .style(chrome::status_style(vm.status.tone))
        .alignment(Alignment::Center);
    f.render_widget(status, chunks[2]);
}
