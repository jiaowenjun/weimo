use super::*;

#[test]
fn open_memo_preview_opens_preview_and_toggles_fullscreen() {
    let mut app = app_for_test();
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
    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Overlay
    );
    assert_eq!(app.state.main.preview.pending_load, None);

    app.dispatch([Action::ToggleMemoPreviewFullscreen]).unwrap();
    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Fullscreen
    );
}

#[test]
fn memo_preview_ctrl_p_opens_command_dock() {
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

    app.on_key(key_mod(KeyCode::Char('p'), KeyModifiers::CONTROL))
        .unwrap();
    assert!(app.command_dock_expanded());
    assert!(app.preview_is_visible());
}

#[test]
fn command_dock_uses_configured_keymap() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.config.keymap.overlay.palette.accept = "Ctrl+O".parse().unwrap();
    app.config.keymap.overlay.palette.close = "Ctrl+W".parse().unwrap();
    app.config.keymap.overlay.palette.up = "k".parse().unwrap();
    app.config.keymap.overlay.palette.down = "j".parse().unwrap();
    app.config.keymap.overlay.palette.backspace = "Ctrl+H".parse().unwrap();

    app.dispatch([Action::ToggleCommandDock]).unwrap();
    move_command_selection_to(&mut app, "toggle_help", key(KeyCode::Char('j')));
    app.dispatch([Action::CommandDockHandle(key_mod(
        KeyCode::Char('o'),
        KeyModifiers::CONTROL,
    ))])
    .unwrap();

    assert!(!app.command_dock_expanded());
    assert!(matches!(
        app.state.global.overlays.top(),
        Some(Overlay::Help(_))
    ));

    app.dispatch([Action::ToggleCommandDock]).unwrap();
    app.dispatch([Action::CommandDockHandle(key_mod(
        KeyCode::Char('w'),
        KeyModifiers::CONTROL,
    ))])
    .unwrap();

    assert!(!app.command_dock_expanded());
}

#[test]
fn docked_memo_preview_esc_closes_preview_and_returns_to_memos() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.layout.main.preview_dock_allowed_by_width = true;
    app.state.main.memos = vec![MemoListEntry {
        id: 1,
        date: "ct".to_string(),
        preview: "p1".to_string(),
    }];
    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));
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
    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Docked
    );
    assert_eq!(app.state.main.focus, Focus::Preview);

    app.on_key(key(KeyCode::Esc)).unwrap();

    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Hidden
    );
    assert_eq!(app.state.main.focus, Focus::MemoList);
}

#[test]
fn memo_preview_h_l_jumps_and_syncs_selection() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.state.main.memo_ids_all = vec![1, 2, 3];
    app.state.main.memos_loaded = 3;
    app.state.main.memos = vec![
        MemoListEntry {
            id: 1,
            date: "ct".to_string(),
            preview: "p1".to_string(),
        },
        MemoListEntry {
            id: 2,
            date: "ct".to_string(),
            preview: "p2".to_string(),
        },
        MemoListEntry {
            id: 3,
            date: "ct".to_string(),
            preview: "p3".to_string(),
        },
    ];
    for id in [1, 2, 3] {
        app.state.main.memo_cache.insert(
            id,
            Memo {
                id,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: format!("memo {}", id),
            },
        );
    }

    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));
    app.dispatch([Action::OpenMemoPreview(1)]).unwrap();

    app.on_key(key(KeyCode::Char('l'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(1));
    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Overlay
    );
    assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(2));

    app.on_key(key(KeyCode::Char('h'))).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(0));
    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Overlay
    );
    assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(1));
}

#[test]
fn memo_preview_h_l_keeps_fullscreen() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.state.main.memo_ids_all = vec![1, 2, 3];
    app.state.main.memos_loaded = 3;
    app.state.main.memos = vec![
        MemoListEntry {
            id: 1,
            date: "ct".to_string(),
            preview: "p1".to_string(),
        },
        MemoListEntry {
            id: 2,
            date: "ct".to_string(),
            preview: "p2".to_string(),
        },
        MemoListEntry {
            id: 3,
            date: "ct".to_string(),
            preview: "p3".to_string(),
        },
    ];
    for id in [1, 2, 3] {
        app.state.main.memo_cache.insert(
            id,
            Memo {
                id,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: format!("memo {}", id),
            },
        );
    }

    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));
    app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
    app.dispatch([Action::ToggleMemoPreviewFullscreen]).unwrap();

    app.on_key(key(KeyCode::Char('l'))).unwrap();
    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Fullscreen
    );
    assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(2));

    app.on_key(key(KeyCode::Char('h'))).unwrap();
    assert_eq!(
        app.state.main.preview.presentation,
        PreviewPresentation::Fullscreen
    );
    assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(1));
}

#[test]
fn memo_preview_overlay_l_enqueues_load_next_page_when_not_loaded() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.state.main.memo_ids_all = vec![1, 2];
    app.state.main.memos_loaded = 1;
    app.state.main.has_more_memos = true;
    app.state.main.next_memo_cursor = Some("cursor-1".to_string());
    app.state.main.memos = vec![MemoListEntry {
        id: 1,
        date: "ct".to_string(),
        preview: "p1".to_string(),
    }];
    app.state.main.memo_cache.insert(
        1,
        Memo {
            id: 1,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec![],
            content: "memo 1".to_string(),
        },
    );
    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));
    app.dispatch([Action::OpenMemoPreview(1)]).unwrap();

    app.on_key(key(KeyCode::Char('l'))).unwrap();
    assert_eq!(
        app.state.main.pending_open_overlay_preview_after_page_load,
        Some(1)
    );
    match app.effects.pop_front() {
        Some(Effect::LoadNextPage { desired_select }) => assert_eq!(desired_select, 1),
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn memo_preview_e_enters_editor_and_closes_preview() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    let memo = Memo {
        id: 1,
        ct: "ct".to_string(),
        mt: "mt".to_string(),
        tags: vec![],
        content: "hello".to_string(),
    };
    app.state.main.memo = Some(memo.clone());
    app.state.main.memo_cache.insert(1, memo);
    app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
    assert!(app.preview_is_visible());

    app.on_key(key(KeyCode::Char('e'))).unwrap();
    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert!(!app.preview_is_visible());
}

#[test]
fn memo_preview_d_prompts_delete_above_preview() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    let memo = Memo {
        id: 1,
        ct: "ct".to_string(),
        mt: "mt".to_string(),
        tags: vec![],
        content: "hello".to_string(),
    };
    app.state.main.memo = Some(memo.clone());
    app.state.main.memo_cache.insert(1, memo);
    app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
    assert!(app.preview_is_visible());

    app.on_key(key(KeyCode::Char('d'))).unwrap();
    assert!(app.preview_is_visible());
    assert!(app.state.global.overlays.has_confirm());
}

#[test]
fn start_edit_memo_closes_preview() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    let memo = Memo {
        id: 1,
        ct: "ct".to_string(),
        mt: "mt".to_string(),
        tags: vec![],
        content: "hello".to_string(),
    };
    app.state.main.memo = Some(memo.clone());
    app.state.main.memo_cache.insert(1, memo);
    app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
    assert!(app.preview_is_visible());

    app.dispatch([Action::StartEditMemo]).unwrap();
    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert!(!app.preview_is_visible());
}

#[test]
fn refresh_all_keeps_preview_visible_and_enqueues_cmd() {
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

    app.dispatch([Action::RefreshAll]).unwrap();
    assert!(app.preview_is_visible());
    match app.effects.pop_front() {
        Some(Effect::RefreshAll) => {}
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn logout_closes_preview() {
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

    app.dispatch([Action::Logout]).unwrap();
    assert!(!app.preview_is_visible());
    assert_eq!(app.state.global.screen, Screen::Login);
}

#[test]
fn memo_preview_gg_jumps_to_first_loaded_memo() {
    use std::time::{Duration, Instant};

    let mut app = app_for_test();
    fill_loaded_memos(&mut app, &[1, 2, 3, 4, 5]);
    app.state.main.selected_memo_row = Some(3);
    app.ui.main.memos_state.select(Some(3));
    app.sync_selected_memo_with_selected_row();
    app.dispatch([Action::OpenMemoPreview(4)]).unwrap();

    let t0 = Instant::now();
    app.dispatch([Action::MemoPreviewGPressed(t0)]).unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(3));

    app.dispatch([Action::MemoPreviewGPressed(t0 + Duration::from_millis(100))])
        .unwrap();
    assert_eq!(app.state.main.selected_memo_row, Some(0));
    assert!(app.state.main.pending_g_at.is_none());
    assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(1));
    assert!(app.preview_is_visible());
}

#[test]
fn memo_preview_g_jumps_to_last_loaded_memo() {
    let mut app = app_for_test();
    fill_loaded_memos(&mut app, &[10, 9, 8]);
    app.dispatch([Action::OpenMemoPreview(10)]).unwrap();

    app.dispatch([Action::MemoPreviewJumpLastLoaded]).unwrap();

    assert_eq!(app.state.main.selected_memo_row, Some(2));
    assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(8));
    assert!(app.preview_is_visible());
}

#[test]
fn memo_preview_pending_g_is_cleared_by_other_preview_actions() {
    use std::time::Instant;

    let mut app = app_for_test();
    fill_loaded_memos(&mut app, &[1, 2, 3]);
    app.dispatch([Action::OpenMemoPreview(2)]).unwrap();

    app.dispatch([Action::MemoPreviewGPressed(Instant::now())])
        .unwrap();
    assert!(app.state.main.pending_g_at.is_some());

    app.dispatch([Action::MemoPreviewScrollBy(1)]).unwrap();
    assert!(app.state.main.pending_g_at.is_none());
}
