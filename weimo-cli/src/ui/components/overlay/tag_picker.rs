use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    prelude::Frame,
    text::{Line, Span},
    widgets::{Clear, Padding, Paragraph},
};
use crate::tui::ratatui_expanded_clear::ExpandedClear;

use crate::config::UiConfig;

use super::super::{chrome, tag_view};
use super::shared::centered_rect;

pub(crate) fn draw_tag_picker(
    f: &mut Frame<'_>,
    tag_state: &mut crate::tui::ratatui_tree::TreeState<String, ()>,
    ui: &UiConfig,
    focused: bool,
) {
    let cfg = &ui.overlay.tag_picker;
    let area = centered_rect(cfg.percent_x, cfg.percent_y, f.area());
    let ec = &ui.overlay.expanded_clear;
    f.render_widget(
        ExpandedClear::new(Clear)
            .bounds(f.area())
            .expand(ec.top, ec.right, ec.bottom, ec.left),
        area,
    );

    let footer_style = chrome::muted_style();
    let block = chrome::rounded_block(
        tag_view::block_title(tag_state.is_search_active(), focused),
        focused,
    )
    .padding(Padding::uniform(1));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    f.render_stateful_widget(
        crate::tui::ratatui_tree::TreeWidget::default().highlight_style(chrome::selected_style()),
        chunks[0],
        tag_state,
    );
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            tag_view::overlay_footer(tag_state.is_search_active()),
            footer_style,
        )))
        .alignment(Alignment::Left),
        chunks[1],
    );
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect, style::Color};
    use crate::tui::ratatui_tree::{TreeNode, TreeState};

    use crate::config::AppConfig;

    use super::draw_tag_picker;

    #[test]
    fn tag_picker_border_and_title_highlight_when_focused() {
        let buffer = render_tag_picker(true);

        assert_eq!(cell_style_for_symbol(&buffer, "╭").fg, Some(Color::Yellow));
        assert_eq!(cell_style_for_symbol(&buffer, "标").fg, Some(Color::Yellow));
    }

    #[test]
    fn tag_picker_border_and_title_remain_gray_when_unfocused() {
        let buffer = render_tag_picker(false);

        assert_eq!(cell_style_for_symbol(&buffer, "╭").fg, Some(Color::Gray));
        assert_eq!(cell_style_for_symbol(&buffer, "标").fg, Some(Color::Gray));
    }

    fn render_tag_picker(focused: bool) -> Buffer {
        let area = Rect::new(0, 0, 40, 12);
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut tag_state = sample_tag_state();

        terminal
            .draw(|f| draw_tag_picker(f, &mut tag_state, &AppConfig::default().ui, focused))
            .unwrap();

        terminal.backend().buffer().clone()
    }

    fn sample_tag_state() -> TreeState<String, ()> {
        let tree =
            TreeNode::new(String::new(), "全部".to_string(), ()).children(vec![TreeNode::new(
                "docs".to_string(),
                "文档".to_string(),
                (),
            )]);
        let mut state = TreeState::new(tree);
        state.expand(&String::new());
        let _ = state.select_id(&"docs".to_string());
        state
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
