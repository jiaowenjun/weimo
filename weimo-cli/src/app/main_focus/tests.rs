use crossterm::event::KeyCode;

use crate::app::test_support::{app_for_test, key};
use crate::app::{App, Focus, MemoListEntry, PreviewPresentation};
use crate::keymap::KeyBindings;
use crate::model::TreeMeta;

fn fill_memos(app: &mut App, len: usize) {
    app.state.main.memos = (0..len)
        .map(|i| MemoListEntry {
            id: i as i64,
            date: String::new(),
            preview: String::new(),
        })
        .collect();
    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));
}

fn setup_tag_tree_with_siblings(app: &mut App) {
    app.state.main.tag_meta = Some(TreeMeta {
        label: "Root".to_string(),
        tag: "root".to_string(),
        item_count: 3,
        children: vec![
            TreeMeta {
                label: "A".to_string(),
                tag: "a".to_string(),
                item_count: 1,
                children: vec![],
            },
            TreeMeta {
                label: "B".to_string(),
                tag: "b".to_string(),
                item_count: 1,
                children: vec![],
            },
            TreeMeta {
                label: "C".to_string(),
                tag: "c".to_string(),
                item_count: 1,
                children: vec![],
            },
        ],
    });
    crate::ui::adapter::tag_tree::rebuild_from_meta(
        &mut app.ui,
        app.state.main.tag_meta.as_ref(),
        Some("b".to_string()),
    );
}

#[test]
fn memos_gg_jumps_to_first_row() {
    let mut app = app_for_test();
    fill_memos(&mut app, 20);
    app.state.main.selected_memo_row = Some(7);
    app.ui.main.memos_state.select(Some(7));

    app.on_key_memos(key(KeyCode::Char('g'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(7));

    app.on_key_memos(key(KeyCode::Char('g'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(0));
    assert!(app.state.main.pending_g_at.is_none());
}

#[test]
fn slash_opens_memo_search_with_existing_query() {
    let mut app = app_for_test();
    app.state.main.focus = Focus::MemoList;
    app.state.main.memo_search.applied = Some("axum".to_string());

    app.on_key_memos(key(KeyCode::Char('/'))).unwrap();

    assert!(app.state.main.memo_search.editing);
    assert_eq!(app.state.main.memo_search.draft, "axum");
}

#[test]
fn memo_search_typing_and_enter_apply_search() {
    let mut app = app_for_test();
    app.state.main.focus = Focus::MemoList;
    app.open_memo_search();

    app.on_key_memo_search(key(KeyCode::Char('a'))).unwrap();
    app.on_key_memo_search(key(KeyCode::Char('x'))).unwrap();
    app.on_key_memo_search(key(KeyCode::Enter)).unwrap();

    assert!(!app.state.main.memo_search.editing);
    assert_eq!(app.state.main.memo_search.applied.as_deref(), Some("ax"));
    match app.effects.pop_front() {
        Some(crate::app::Effect::LoadMemoList { filter, reason }) => {
            assert_eq!(filter.text.as_deref(), Some("ax"));
            assert_eq!(reason, crate::app::MemoListLoadReason::SearchApplied);
        }
        other => panic!("unexpected effect: {other:?}"),
    }
}

#[test]
fn memo_search_escape_discards_draft() {
    let mut app = app_for_test();
    app.state.main.focus = Focus::MemoList;
    app.state.main.memo_search.applied = Some("keep".to_string());
    app.open_memo_search();
    app.on_key_memo_search(key(KeyCode::Char('x'))).unwrap();

    app.on_key_memo_search(key(KeyCode::Esc)).unwrap();

    assert!(!app.state.main.memo_search.editing);
    assert_eq!(app.state.main.memo_search.applied.as_deref(), Some("keep"));
    assert_eq!(app.state.main.memo_search.draft, "keep");
    assert!(app.effects.is_empty());
}

#[test]
fn memos_jump_top_sequence_can_be_overridden_by_config() {
    let mut app = app_for_test();
    fill_memos(&mut app, 20);
    app.state.main.selected_memo_row = Some(7);
    app.ui.main.memos_state.select(Some(7));
    app.config.keymap.main.memos.jump_top = "x x".parse::<KeyBindings>().unwrap();

    app.on_key_memos(key(KeyCode::Char('g'))).unwrap();
    app.on_key_memos(key(KeyCode::Char('g'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(7));

    app.on_key_memos(key(KeyCode::Char('x'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(7));

    app.on_key_memos(key(KeyCode::Char('x'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(0));
}

#[test]
fn memos_pending_g_is_cleared_by_other_keys() {
    let mut app = app_for_test();
    fill_memos(&mut app, 20);
    app.state.main.selected_memo_row = Some(7);
    app.ui.main.memos_state.select(Some(7));

    app.on_key_memos(key(KeyCode::Char('g'))).unwrap();
    app.on_key_memos(key(KeyCode::Char('j'))).unwrap();
    assert!(app.state.main.pending_g_at.is_none());

    app.on_key_memos(key(KeyCode::Char('g'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(8));
}

#[test]
fn memos_g_jumps_to_last_loaded_row() {
    let mut app = app_for_test();
    fill_memos(&mut app, 12);

    app.on_key_memos(key(KeyCode::Char('G'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(11));
}

#[test]
fn memos_page_up_and_down_move_by_visible_rows() {
    let mut app = app_for_test();
    fill_memos(&mut app, 50);
    app.layout.main.memo_list_visible_rows = 6;
    app.state.main.selected_memo_row = Some(10);
    app.ui.main.memos_state.select(Some(10));

    app.on_key_memos(key(KeyCode::PageDown)).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(15));

    app.on_key_memos(key(KeyCode::PageUp)).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(10));
}

#[test]
fn memos_default_arrow_and_home_end_keys_do_not_move() {
    let mut app = app_for_test();
    fill_memos(&mut app, 12);
    app.state.main.selected_memo_row = Some(5);
    app.ui.main.memos_state.select(Some(5));

    app.on_key_memos(key(KeyCode::Up)).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(5));

    app.on_key_memos(key(KeyCode::Down)).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(5));

    app.on_key_memos(key(KeyCode::Home)).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(5));

    app.on_key_memos(key(KeyCode::End)).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(5));
}

#[test]
fn memos_space_opens_preview() {
    let mut app = app_for_test();
    app.state.main.memos = vec![MemoListEntry {
        id: 42,
        date: String::new(),
        preview: String::new(),
    }];
    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));

    app.on_key_memos(key(KeyCode::Char(' '))).unwrap();

    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Overlay
    );
    assert_eq!(app.state.main.preview.pending_load, Some(42));
}

#[test]
fn memos_enter_does_not_open_preview() {
    let mut app = app_for_test();
    app.state.main.memos = vec![MemoListEntry {
        id: 42,
        date: String::new(),
        preview: String::new(),
    }];
    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));

    app.on_key_memos(key(KeyCode::Enter)).unwrap();

    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Hidden
    );
    assert_eq!(app.state.main.preview.pending_load, None);
    assert!(app.effects.is_empty());
}

#[test]
fn memos_open_docked_preview_focuses_preview() {
    let mut app = app_for_test();
    app.layout.main.preview_dock_allowed_by_width = true;
    app.state.main.focus = Focus::MemoList;
    app.state.main.memos = vec![MemoListEntry {
        id: 42,
        date: String::new(),
        preview: String::new(),
    }];
    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));

    app.on_key_memos(key(KeyCode::Char(' '))).unwrap();

    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Docked
    );
    assert_eq!(app.state.main.focus, Focus::Preview);
    assert_eq!(app.state.main.preview.pending_load, Some(42));
}

#[test]
fn memos_esc_no_longer_focuses_tags_by_default() {
    let mut app = app_for_test();
    app.state.main.focus = Focus::MemoList;

    app.on_key_memos(key(KeyCode::Esc)).unwrap();

    assert_eq!(app.state.main.focus, Focus::MemoList);
}

#[test]
fn tags_uppercase_j_k_move_between_siblings() {
    let mut app = app_for_test();
    setup_tag_tree_with_siblings(&mut app);

    app.on_key_tags(key(KeyCode::Char('J'))).unwrap();
    assert_eq!(app.ui.main.tag_state.selected_id(), Some(&"c".to_string()));

    app.on_key_tags(key(KeyCode::Char('K'))).unwrap();
    assert_eq!(app.ui.main.tag_state.selected_id(), Some(&"b".to_string()));
}

#[test]
fn tags_ignore_up_down_arrows() {
    let mut app = app_for_test();
    setup_tag_tree_with_siblings(&mut app);

    app.on_key_tags(key(KeyCode::Down)).unwrap();
    app.on_key_tags(key(KeyCode::Up)).unwrap();

    assert_eq!(app.ui.main.tag_state.selected_id(), Some(&"b".to_string()));
}
