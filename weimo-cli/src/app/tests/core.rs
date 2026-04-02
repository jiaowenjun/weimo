use super::*;

#[test]
fn apply_saved_memo_to_local_state_updates_cache_memo_and_list_preview() {
    let mut app = app_for_test();
    app.state.main.memo_cache.insert(
        1,
        Memo {
            id: 1,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec!["old".to_string()],
            content: "old content".to_string(),
        },
    );
    app.state.main.memo = Some(Memo {
        id: 1,
        ct: "ct".to_string(),
        mt: "mt".to_string(),
        tags: vec!["old".to_string()],
        content: "old content".to_string(),
    });
    app.state.main.memos = vec![MemoListEntry {
        id: 1,
        date: "2026-01-01".to_string(),
        preview: "old".to_string(),
    }];

    let info = MemoCreate {
        content: "new content".to_string(),
        tags: vec!["new".to_string()],
    };
    app.apply_saved_memo_to_local_state(1, &info);

    let cached = app.state.main.memo_cache.get(&1).unwrap();
    assert_eq!(cached.content, "new content");
    assert_eq!(cached.tags, vec!["new".to_string()]);
    let selected = app.state.main.memo.as_ref().unwrap();
    assert_eq!(selected.content, "new content");
    assert_eq!(selected.tags, vec!["new".to_string()]);
    assert_eq!(
        app.state.main.memos[0].preview,
        memo::memo_preview("new content")
    );
}

#[test]
fn help_key_matches_ctrl_h_only() {
    let cfg = crate::config::AppConfig::default();
    assert!(
        cfg.keymap
            .global
            .toggle_help
            .matches_any_chord(key_mod(KeyCode::Char('h'), KeyModifiers::CONTROL))
    );
    assert!(
        !cfg.keymap
            .global
            .toggle_help
            .matches_any_chord(key(KeyCode::Char('?')))
    );
    assert!(
        !cfg.keymap
            .global
            .toggle_help
            .matches_any_chord(key(KeyCode::F(1)))
    );
}

#[test]
fn preview_markdown_source_moves_tags_to_final_editor_style_line() {
    let m = Memo {
        id: 42,
        ct: "2026-01-01".to_string(),
        mt: "2026-01-02".to_string(),
        tags: vec!["a".to_string(), "b".to_string()],
        content: "hello".to_string(),
    };
    let s = App::preview_markdown_source(&m);
    assert!(!s.contains("42"));
    assert!(!s.contains("2026-01-01"));
    assert!(!s.contains("2026-01-02"));
    assert!(s.contains("hello"));
    assert!(!s.contains("标签:"));
    assert!(s.ends_with("#a #b"));
}

#[test]
fn preview_markdown_source_supports_slash_tags_and_omits_empty_tag_placeholder() {
    let m = Memo {
        id: 42,
        ct: "2026-01-01".to_string(),
        mt: "2026-01-02".to_string(),
        tags: vec!["tag/name".to_string()],
        content: "hello".to_string(),
    };
    let s = App::preview_markdown_source(&m);
    assert!(s.ends_with("#tag/name"));
    assert!(!s.contains("(无)"));
    assert!(!s.contains("标签:"));
}

#[test]
fn preview_markdown_source_omits_tag_line_when_no_tags() {
    let m = Memo {
        id: 42,
        ct: "2026-01-01".to_string(),
        mt: "2026-01-02".to_string(),
        tags: vec![],
        content: "hello".to_string(),
    };
    let s = App::preview_markdown_source(&m);
    assert!(s.contains("hello"));
    assert!(!s.contains("(无)"));
    assert!(!s.contains("标签:"));
    assert!(!s.ends_with('#'));
}

#[test]
fn preview_markdown_source_keeps_final_tag_line_when_content_is_empty() {
    let m = Memo {
        id: 42,
        ct: "2026-01-01".to_string(),
        mt: "2026-01-02".to_string(),
        tags: vec!["tag/name".to_string()],
        content: "".to_string(),
    };
    let s = App::preview_markdown_source(&m);
    assert!(!s.contains("2026-01-01"));
    assert!(!s.contains("2026-01-02"));
    assert!(s.ends_with("#tag/name"));
    assert!(!s.contains("标签:"));
}

#[test]
fn apply_command_result_create_update_delete_do_not_emit_result_status() {
    let mut app = app_for_test();

    app.apply_command_result(CommandResult::CreateMemo {
        token: CommandToken {
            epoch: app.command_epoch,
            request_id: 1,
        },
        result: Ok(42),
    })
    .unwrap();
    assert!(app.state.global.status.is_empty());

    app.apply_command_result(CommandResult::UpdateMemo {
        token: CommandToken {
            epoch: app.command_epoch,
            request_id: 2,
        },
        id: 42,
        info: MemoCreate {
            content: "world".to_string(),
            tags: vec![],
        },
        result: Ok(42),
    })
    .unwrap();
    assert!(app.state.global.status.is_empty());

    app.apply_command_result(CommandResult::DeleteMemo {
        token: CommandToken {
            epoch: app.command_epoch,
            request_id: 3,
        },
        id: 42,
        result: Ok(42),
    })
    .unwrap();
    assert!(app.state.global.status.is_empty());
}

#[test]
fn stale_command_result_is_ignored_after_logout_bumps_epoch() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.state.main.selected_memo_row = Some(0);
    app.state.main.memos = vec![MemoListEntry {
        id: 42,
        date: String::new(),
        preview: String::new(),
    }];
    app.ui.main.memos_state.select(Some(0));

    app.dispatch([Action::OpenMemoPreview(42)]).unwrap();
    let stale_epoch = app.command_epoch;

    app.logout();
    assert_eq!(app.state.global.screen, Screen::Login);

    app.apply_command_result(CommandResult::LoadMemo {
        token: CommandToken {
            epoch: stale_epoch,
            request_id: 99,
        },
        id: 42,
        result: Ok(MemoPayload {
            id: 42,
            ct: "2026-01-01".to_string(),
            mt: "2026-01-01".to_string(),
            tags: vec!["x".to_string()],
            content: "stale".to_string(),
        }),
    })
    .unwrap();

    assert!(app.state.main.memo_cache.is_empty());
    assert!(app.state.main.memo.is_none());
    assert_eq!(app.state.global.screen, Screen::Login);
}

#[test]
fn toggle_sidebar_changes_focus_without_result_status() {
    let mut app = app_for_test();
    app.state.main.focus = Focus::Sidebar;

    app.dispatch([Action::ToggleSidebar]).unwrap();

    assert!(!app.state.main.sidebar_visible);
    assert_eq!(app.state.main.focus, Focus::MemoList);
    assert!(app.state.global.status.is_empty());

    app.dispatch([Action::ToggleSidebar]).unwrap();

    assert!(app.state.main.sidebar_visible);
    assert_eq!(app.state.main.focus, Focus::Sidebar);
    assert!(app.state.global.status.is_empty());
}

#[test]
fn set_focus_tags_is_ignored_when_sidebar_is_hidden() {
    let mut app = app_for_test();
    app.state.main.sidebar_visible = false;
    app.state.main.focus = Focus::MemoList;

    app.dispatch([Action::SetFocus(Focus::Sidebar)]).unwrap();

    assert_eq!(app.state.main.focus, Focus::MemoList);
}

#[test]
fn build_memo_list_entries_matches_by_id_and_fills_missing_as_empty() {
    let ids = vec![2, 1];
    let memos = vec![Memo {
        id: 1,
        ct: "2026-01-20".to_string(),
        mt: "2026-01-20 12:34".to_string(),
        tags: vec![],
        content: "hello".to_string(),
    }];
    let out = build_memo_list_entries(&ids, &memos);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].id, 2);
    assert_eq!(out[0].date, "");
    assert_eq!(out[0].preview, "");
    assert_eq!(out[1].id, 1);
    assert_eq!(out[1].date, "2026-01-20");
    assert_eq!(out[1].preview, "hello");
}

#[test]
fn memos_next_enqueues_load_next_page_when_more_ids_exist() {
    let mut app = app_for_test();
    app.state.main.memo_ids_all = vec![10, 9];
    app.state.main.memos_loaded = 1;
    app.state.main.has_more_memos = true;
    app.state.main.next_memo_cursor = Some("cursor-1".to_string());
    app.state.main.memos = vec![MemoListEntry {
        id: 10,
        date: "2026-01-20".to_string(),
        preview: "p".to_string(),
    }];
    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));

    app.memos_next();

    let effect = app.effects.pop_front().unwrap();
    match effect {
        Effect::LoadNextPage { desired_select } => assert_eq!(desired_select, 1),
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn delete_memo_by_id_enqueues_effect_without_status() {
    let mut app = app_for_test();

    app.delete_memo_by_id(42).unwrap();

    assert!(app.state.global.status.is_empty());
    match app.effects.pop_front() {
        Some(Effect::DeleteMemo { id }) => assert_eq!(id, 42),
        other => panic!("unexpected effect: {:?}", other),
    }
}
