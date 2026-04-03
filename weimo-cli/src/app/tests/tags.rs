use super::*;

#[test]
fn select_tag_focuses_tags_when_sidebar_is_visible() {
    let mut app = app_for_test();
    app.state.main.focus = Focus::MemoList;

    app.dispatch([Action::SelectTag]).unwrap();

    assert_eq!(app.state.main.focus, Focus::Sidebar);
    assert!(!app.state.global.overlays.has_tag_picker());
}

#[test]
fn select_tag_opens_picker_when_sidebar_is_hidden_without_status() {
    let mut app = app_for_test();
    app.state.main.sidebar_visible = false;
    app.state.main.focus = Focus::MemoList;

    app.dispatch([Action::SelectTag]).unwrap();

    assert_eq!(app.state.main.focus, Focus::MemoList);
    assert!(app.state.global.overlays.has_tag_picker());
    assert!(app.state.global.status.is_empty());
}

#[test]
fn activate_selected_tag_closes_picker_and_switches_to_memos() {
    let mut app = app_for_test();
    setup_simple_tag_tree(&mut app);
    app.state.main.focus = Focus::Sidebar;
    app.dispatch([Action::OpenTagPicker]).unwrap();

    app.dispatch([Action::ActivateSelectedTag]).unwrap();

    assert!(!app.state.global.overlays.has_tag_picker());
    assert_eq!(app.state.main.focus, Focus::MemoList);
    assert_eq!(app.state.main.selected_tag, "a");
    match app.effects.pop_front() {
        Some(Effect::LoadMemoList { filter, reason }) => {
            assert_eq!(filter.tag.as_deref(), Some("a"));
            assert_eq!(reason, MemoListLoadReason::TagChanged);
        }
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn activating_selected_tag_preserves_applied_search_filter() {
    let mut app = app_for_test();
    setup_simple_tag_tree(&mut app);
    app.state.main.memo_search.applied = Some("axum".to_string());

    app.dispatch([Action::ActivateSelectedTag]).unwrap();

    match app.effects.pop_front() {
        Some(Effect::LoadMemoList { filter, reason }) => {
            assert_eq!(filter.tag.as_deref(), Some("a"));
            assert_eq!(filter.text.as_deref(), Some("axum"));
            assert_eq!(reason, MemoListLoadReason::TagChanged);
        }
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn command_dock_select_tag_closes_preview_and_focuses_tags_when_sidebar_is_visible() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.state.main.memo_cache.insert(
        1,
        Memo {
            id: 1,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec![],
            content: "hello".to_string(),
        },
    );
    app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
    assert!(app.preview_is_visible());

    app.dispatch([Action::ToggleCommandDock]).unwrap();
    move_command_selection_to(&mut app, "select_tag", key(KeyCode::Char('j')));
    app.dispatch([Action::CommandDockHandle(key(KeyCode::Enter))])
        .unwrap();

    assert_eq!(app.state.main.focus, Focus::Sidebar);
    assert!(!app.command_dock_expanded());
    assert!(!app.preview_is_visible());
    assert!(!app.state.global.overlays.has_tag_picker());
}

#[test]
fn command_dock_select_tag_closes_preview_and_opens_picker_when_sidebar_is_hidden() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.state.main.sidebar_visible = false;
    app.state.main.memo_cache.insert(
        1,
        Memo {
            id: 1,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec![],
            content: "hello".to_string(),
        },
    );
    app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
    assert!(app.preview_is_visible());

    app.dispatch([Action::ToggleCommandDock]).unwrap();
    move_command_selection_to(&mut app, "select_tag", key(KeyCode::Char('j')));
    app.dispatch([Action::CommandDockHandle(key(KeyCode::Enter))])
        .unwrap();

    assert_eq!(app.state.main.focus, Focus::MemoList);
    assert!(!app.command_dock_expanded());
    assert!(!app.preview_is_visible());
    assert!(app.state.global.overlays.has_tag_picker());
}

#[test]
fn tags_left_collapses_when_expanded() {
    let mut app = app_for_test();
    setup_simple_tag_tree(&mut app);

    app.ui.main.tag_state.left();

    assert!(!app.ui.main.tag_state.is_expanded(&"a".to_string()));
    assert_eq!(app.ui.main.tag_state.rows_count(), 1);
    assert_eq!(app.selected_tag_in_list().as_deref(), Some("a"));
}

#[test]
fn tags_left_selects_parent_when_not_collapsing() {
    let mut app = app_for_test();
    setup_simple_tag_tree(&mut app);
    app.ui.main.tag_state.right();

    app.ui.main.tag_state.left();

    assert_eq!(app.selected_tag_in_list().as_deref(), Some("a"));
}

#[test]
fn tags_right_expands_when_collapsed() {
    let mut app = app_for_test();
    setup_simple_tag_tree(&mut app);
    app.ui.main.tag_state.left();

    app.ui.main.tag_state.right();

    assert!(app.ui.main.tag_state.is_expanded(&"a".to_string()));
    assert_eq!(app.ui.main.tag_state.rows_count(), 2);
    assert_eq!(app.selected_tag_in_list().as_deref(), Some("a"));
}

#[test]
fn tags_right_selects_first_child_when_already_expanded() {
    let mut app = app_for_test();
    setup_simple_tag_tree(&mut app);

    app.ui.main.tag_state.right();

    assert_eq!(app.selected_tag_in_list().as_deref(), Some("b"));
}
