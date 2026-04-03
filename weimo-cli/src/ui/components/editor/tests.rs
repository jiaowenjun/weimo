use crate::tui::ratatui_vi::{TextareaCache, ViEditor};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Color, Modifier},
};

use crate::{
    app::{AppState, Confirm},
    config::{KeymapConfig, UiConfig},
    model::TreeMeta,
    ui::vm::EditorVm,
};

use super::completion::{popup_area, visible_window};
use super::footer::{editor_cursor_text, editor_ex_command_text, editor_status_text};
use super::{draw, status_bar_left_text};

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: KeyModifiers::empty(),
        kind: KeyEventKind::Press,
        state: KeyEventState::empty(),
    }
}

#[test]
fn popup_prefers_below_cursor_when_space_is_available() {
    let area = popup_area(Rect::new(0, 0, 40, 20), (10, 5), 12, 5);
    assert_eq!(area, Rect::new(11, 6, 12, 5));
}

#[test]
fn popup_flips_above_when_near_bottom() {
    let area = popup_area(Rect::new(0, 0, 40, 10), (10, 8), 12, 5);
    assert_eq!(area, Rect::new(11, 4, 12, 5));
}

#[test]
fn visible_window_keeps_selected_item_in_view() {
    assert_eq!(visible_window(3, 1, 6), (0, 3));
    assert_eq!(visible_window(10, 0, 6), (0, 6));
    assert_eq!(visible_window(10, 5, 6), (2, 8));
    assert_eq!(visible_window(10, 9, 6), (4, 10));
}

#[test]
fn editor_footer_shows_insert_mode_and_one_based_cursor() {
    let mut vim = ViEditor::from_text("hello\nworld");
    let _ = vim.handle_key(key(KeyCode::Char('i')).into());
    vim.buffer_mut().set_cursor(1, 2);

    assert_eq!(editor_status_text(&vim), "插入模式");
    assert_eq!(editor_cursor_text(&vim), "行 2, 列 3");
    assert_eq!(status_bar_left_text(&vim), "插入模式 · 行 2, 列 3");
}

#[test]
fn editor_footer_shows_cmdline_input_in_ex_mode() {
    let mut vim = ViEditor::from_text("hello");
    let _ = vim.handle_key(key(KeyCode::Char(':')).into());
    let _ = vim.handle_key(key(KeyCode::Char('w')).into());
    let _ = vim.handle_key(key(KeyCode::Char('q')).into());

    assert_eq!(editor_status_text(&vim), "命令模式");
    assert_eq!(editor_ex_command_text(&vim), Some(":wq".to_string()));
    assert_eq!(status_bar_left_text(&vim), "命令模式 · 行 1, 列 6 · :wq");
}

#[test]
fn draw_highlights_editor_border_and_title_when_directly_focused() {
    let mut state = AppState::default();
    state.editor.vim = ViEditor::from_text("hello\nworld");
    let _ = state.editor.vim.handle_key(key(KeyCode::Char('i')).into());
    state.editor.vim.buffer_mut().set_cursor(1, 2);

    let (buffer, cursor) = render_editor(&state, false, Rect::new(0, 0, 24, 8));

    assert_eq!(buffer[(0, 0)].symbol(), "╭");
    assert_eq!(buffer[(0, 0)].style().fg, Some(Color::Yellow));
    assert_eq!(cell_style_for_symbol(&buffer, "笔").fg, Some(Color::Yellow));
    assert!(
        cell_style_for_symbol(&buffer, "笔")
            .add_modifier
            .contains(Modifier::BOLD)
    );
    assert_ne!(cursor, Position::ORIGIN);
}

#[test]
fn draw_keeps_editor_unfocused_when_overlay_takes_input() {
    let mut state = AppState::default();
    state.main.tag_meta = Some(sample_tag_meta());
    state.editor.vim = ViEditor::from_text("#do");
    let _ = state.editor.vim.handle_key(key(KeyCode::Char('A')).into());
    state.global.overlays.push_confirm(Confirm::DiscardEditor);

    let (buffer, cursor) = render_editor(&state, true, Rect::new(0, 0, 32, 10));

    assert_eq!(buffer[(0, 0)].style().fg, Some(Color::Gray));
    assert_eq!(cell_style_for_symbol(&buffer, "笔").fg, Some(Color::Gray));
    assert_eq!(cursor, Position::ORIGIN);
    assert!(!buffer_contains_symbol(&buffer, "标"));
}

fn render_editor(state: &AppState, overlay_active: bool, area: Rect) -> (Buffer, Position) {
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut textarea_cache = TextareaCache::default();
    terminal
        .draw(|f| {
            draw(
                f,
                EditorVm::new(state),
                overlay_active,
                area,
                &mut textarea_cache,
                &UiConfig::default(),
                &KeymapConfig::default(),
            );
        })
        .unwrap();

    (
        terminal.backend().buffer().clone(),
        terminal.get_cursor_position().unwrap(),
    )
}

fn cell_style_for_symbol(buffer: &Buffer, symbol: &str) -> ratatui::style::Style {
    buffer
        .content()
        .iter()
        .find(|cell| cell.symbol() == symbol)
        .unwrap_or_else(|| panic!("symbol {symbol} not found in buffer"))
        .style()
}

fn buffer_contains_symbol(buffer: &Buffer, symbol: &str) -> bool {
    buffer.content().iter().any(|cell| cell.symbol() == symbol)
}

fn sample_tag_meta() -> TreeMeta {
    TreeMeta {
        label: "全部".to_string(),
        tag: String::new(),
        item_count: 2,
        children: vec![TreeMeta {
            label: "docs".to_string(),
            tag: "docs".to_string(),
            item_count: 1,
            children: vec![TreeMeta {
                label: "search".to_string(),
                tag: "docs/search".to_string(),
                item_count: 1,
                children: vec![],
            }],
        }],
    }
}
