use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    prelude::Frame,
    style::Modifier,
    text::{Line, Span, Text},
    widgets::{Clear, Paragraph, Wrap},
};
use crate::tui::ratatui_expanded_clear::ExpandedClear;

use crate::app::Confirm;
use crate::config::{KeymapConfig, UiConfig};
use crate::ui::vm::ConfirmVm;

use super::super::chrome;
use super::shared::centered_rect;

pub(crate) fn draw_confirm(f: &mut Frame<'_>, vm: ConfirmVm, keymap: &KeymapConfig, ui: &UiConfig) {
    let cfg = &ui.overlay.confirm;
    let area = centered_rect(cfg.percent_x, cfg.percent_y, f.area());
    let ec = &ui.overlay.expanded_clear;
    f.render_widget(
        ExpandedClear::new(Clear)
            .bounds(f.area())
            .expand(ec.top, ec.right, ec.bottom, ec.left),
        area,
    );

    let (title, body, primary_label) = match vm.confirm {
        Confirm::DeleteMemo { .. } => ("删除笔记", delete_memo_confirm_body(), "确认删除"),
        Confirm::DiscardEditor => (
            "丢弃更改",
            vec![
                Line::from("检测到未保存的更改。"),
                Line::from("确认丢弃并返回？"),
                Line::from(""),
            ],
            "丢弃更改",
        ),
    };

    let block = chrome::modal_block(chrome::title(title, false));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(cfg.button_row_height),
        ])
        .split(inner);

    let dialog = Paragraph::new(Text::from(body)).wrap(Wrap { trim: false });
    f.render_widget(dialog, chunks[0]);

    let btn_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(cfg.button_left_percent),
            Constraint::Percentage(cfg.button_gap_percent),
            Constraint::Percentage(cfg.button_right_percent),
        ])
        .split(chunks[1]);

    let primary_style = chrome::primary_style();
    let secondary_style = chrome::muted_style();
    let yes_key = keymap.overlay.confirm.yes.display();
    let no_key = keymap.overlay.confirm.no.display();

    let primary = Paragraph::new(Line::from(vec![
        Span::raw(primary_label),
        Span::raw(" "),
        Span::styled(yes_key, primary_style),
    ]))
    .style(primary_style)
    .alignment(Alignment::Center)
    .block(chrome::plain_rounded_block().border_style(primary_style));
    f.render_widget(primary, btn_chunks[0]);

    let cancel = Paragraph::new(Line::from(vec![
        Span::raw("取消"),
        Span::raw(" "),
        Span::styled(no_key, chrome::muted_style().add_modifier(Modifier::BOLD)),
    ]))
    .style(secondary_style)
    .alignment(Alignment::Center)
    .block(chrome::plain_rounded_block().border_style(secondary_style));
    f.render_widget(cancel, btn_chunks[2]);
}

fn delete_memo_confirm_body() -> Vec<Line<'static>> {
    vec![
        Line::from("将删除当前笔记。"),
        Line::from("此操作不可撤销。"),
        Line::from(""),
    ]
}

#[cfg(test)]
mod tests {
    use super::delete_memo_confirm_body;

    #[test]
    fn delete_memo_confirm_body_omits_memo_id() {
        let body = delete_memo_confirm_body();
        let text = body
            .iter()
            .flat_map(|line| line.spans.iter().map(|span| span.content.as_ref()))
            .collect::<String>();

        assert!(text.contains("将删除当前笔记。"));
        assert!(!text.contains('#'));
    }
}
