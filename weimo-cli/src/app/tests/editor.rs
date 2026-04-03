use super::*;

#[test]
fn start_create_memo_includes_selected_tag() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.state.main.selected_tag = "t".to_string();

    app.start_create_memo();

    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert!(app.state.editor.vim.buffer().text().contains("#t"));
    assert_eq!(app.state.editor.vim.buffer().cursor(), (0, 0));
    assert!(!app.state.editor.vim.dirty());
    match app.state.editor.edit_kind {
        EditKind::Create => {}
        _ => panic!("unexpected edit_kind"),
    }
}

#[test]
fn start_edit_memo_appends_tags_on_last_paragraph() {
    let mut app = app_for_test();
    app.state.global.screen = Screen::Workspace;
    app.state.main.memo = Some(Memo {
        id: 7,
        ct: "ct".to_string(),
        mt: "mt".to_string(),
        tags: vec!["a".to_string(), "b".to_string()],
        content: "hello".to_string(),
    });

    app.start_edit_memo();

    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert!(app.state.global.status.is_empty());
    assert!(app.state.editor.vim.buffer().text().contains("\n\n#a #b"));
    match app.state.editor.edit_kind {
        EditKind::Update(7) => {}
        _ => panic!("unexpected edit_kind"),
    }
}

#[test]
fn editor_esc_does_not_exit_only_switches_mode() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("a");
    app.on_key(key(KeyCode::Char('i'))).unwrap();
    app.on_key(key(KeyCode::Char('x'))).unwrap();

    app.on_key(key(KeyCode::Esc)).unwrap();

    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert_eq!(
        app.state.editor.vim.mode(),
        crate::tui::ratatui_vi::ViMode::Normal
    );
    assert!(!app.state.global.overlays.has_confirm());
}

#[test]
fn editor_esc_exits_in_normal_when_not_dirty() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("hello");

    app.on_key(key(KeyCode::Esc)).unwrap();

    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Hidden);
}

#[test]
fn editor_esc_in_normal_opens_discard_confirm_when_dirty() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("a");

    app.on_key(key(KeyCode::Char('i'))).unwrap();
    app.on_key(key(KeyCode::Char('x'))).unwrap();
    app.on_key(key(KeyCode::Esc)).unwrap();
    assert!(app.state.editor.vim.dirty());
    assert_eq!(
        app.state.editor.vim.mode(),
        crate::tui::ratatui_vi::ViMode::Normal
    );

    app.on_key(key(KeyCode::Esc)).unwrap();

    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert!(matches!(
        app.state.global.overlays.top(),
        Some(Overlay::Confirm(Confirm::DiscardEditor))
    ));
}

#[test]
fn confirm_overlay_y_and_n_no_longer_trigger_default_actions() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("a");

    app.on_key(key(KeyCode::Char('i'))).unwrap();
    app.on_key(key(KeyCode::Char('x'))).unwrap();
    app.on_key(key(KeyCode::Esc)).unwrap();
    app.on_key(key(KeyCode::Esc)).unwrap();
    assert!(matches!(
        app.state.global.overlays.top(),
        Some(Overlay::Confirm(Confirm::DiscardEditor))
    ));

    app.on_key(key(KeyCode::Char('y'))).unwrap();
    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert!(matches!(
        app.state.global.overlays.top(),
        Some(Overlay::Confirm(Confirm::DiscardEditor))
    ));

    app.on_key(key(KeyCode::Char('n'))).unwrap();
    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert!(matches!(
        app.state.global.overlays.top(),
        Some(Overlay::Confirm(Confirm::DiscardEditor))
    ));
}

#[test]
fn confirm_overlay_enter_and_esc_remain_default_actions() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("a");

    app.on_key(key(KeyCode::Char('i'))).unwrap();
    app.on_key(key(KeyCode::Char('x'))).unwrap();
    app.on_key(key(KeyCode::Esc)).unwrap();
    app.on_key(key(KeyCode::Esc)).unwrap();
    assert!(matches!(
        app.state.global.overlays.top(),
        Some(Overlay::Confirm(Confirm::DiscardEditor))
    ));

    app.on_key(key(KeyCode::Esc)).unwrap();
    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
    assert!(!app.state.global.overlays.has_confirm());

    app.on_key(key(KeyCode::Esc)).unwrap();
    assert!(matches!(
        app.state.global.overlays.top(),
        Some(Overlay::Confirm(Confirm::DiscardEditor))
    ));

    app.on_key(key(KeyCode::Enter)).unwrap();
    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Hidden);
    assert!(!app.state.global.overlays.has_confirm());
}

#[test]
fn editor_dd_deletes_current_line_and_sets_dirty() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("a\nb\nc");
    app.state.editor.vim.buffer_mut().set_cursor(1, 0);

    app.on_key(key(KeyCode::Char('d'))).unwrap();
    app.on_key(key(KeyCode::Char('d'))).unwrap();

    assert_eq!(app.state.editor.vim.buffer().text(), "a\nc");
    assert!(app.state.editor.vim.dirty());
}

#[test]
fn editor_gg_and_g_jump_to_first_and_last_line() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("a\nb\nc");
    app.state.editor.vim.buffer_mut().set_cursor(2, 0);

    app.on_key(key(KeyCode::Char('g'))).unwrap();
    app.on_key(key(KeyCode::Char('g'))).unwrap();
    assert_eq!(app.state.editor.vim.buffer().cursor().0, 0);

    app.on_key(key(KeyCode::Char('G'))).unwrap();
    assert_eq!(app.state.editor.vim.buffer().cursor().0, 2);
}

#[test]
fn editor_o_inserts_line_below_and_enters_insert() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("a\nc");
    app.state.editor.vim.buffer_mut().set_cursor(0, 0);

    app.on_key(key(KeyCode::Char('o'))).unwrap();

    assert_eq!(app.state.editor.vim.buffer().text(), "a\n\nc");
    assert_eq!(app.state.editor.vim.buffer().cursor(), (1, 0));
    assert_eq!(
        app.state.editor.vim.mode(),
        crate::tui::ratatui_vi::ViMode::Insert
    );
    assert!(app.state.editor.vim.dirty());
}

#[test]
fn editor_cmdline_q_exits_when_not_dirty() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("hello");

    app.on_key(key(KeyCode::Char(':'))).unwrap();
    app.on_key(key(KeyCode::Char('q'))).unwrap();
    app.on_key(key(KeyCode::Enter)).unwrap();

    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Hidden);
}

#[test]
fn editor_cmdline_wq_enqueues_save() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.edit_kind = EditKind::Create;
    app.state.editor.vim = ViEditor::from_text("hello");

    app.on_key(key(KeyCode::Char(':'))).unwrap();
    app.on_key(key(KeyCode::Char('w'))).unwrap();
    app.on_key(key(KeyCode::Char('q'))).unwrap();
    app.on_key(key(KeyCode::Enter)).unwrap();

    assert_eq!(app.state.editor.save_on_success, SaveOnSuccess::Exit);

    let effect = app.effects.pop_front().unwrap();
    match effect {
        Effect::CreateMemo(info) => {
            assert_eq!(info.content, "hello");
        }
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn editor_cmdline_w_enqueues_save_without_exit_intent() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.edit_kind = EditKind::Create;
    app.state.editor.vim = ViEditor::from_text("hello");

    app.on_key(key(KeyCode::Char(':'))).unwrap();
    app.on_key(key(KeyCode::Char('w'))).unwrap();
    app.on_key(key(KeyCode::Enter)).unwrap();

    assert_eq!(app.state.editor.save_on_success, SaveOnSuccess::Stay);

    let effect = app.effects.pop_front().unwrap();
    match effect {
        Effect::CreateMemo(info) => {
            assert_eq!(info.content, "hello");
        }
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn editor_command_save_from_insert_does_not_insert_cmdline() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.edit_kind = EditKind::Create;
    app.state.editor.vim = ViEditor::from_text("hello");

    app.on_key(key(KeyCode::Char('i'))).unwrap();
    assert_eq!(
        app.state.editor.vim.mode(),
        crate::tui::ratatui_vi::ViMode::Insert
    );
    assert!(!app.state.editor.vim.dirty());

    let actions = crate::app::command::run_command("editor_save", &app.state);
    app.dispatch(actions).unwrap();

    assert_eq!(app.state.editor.vim.buffer().text(), "hello");

    let effect = app.effects.pop_front().unwrap();
    match effect {
        Effect::CreateMemo(info) => {
            assert_eq!(info.content, "hello");
        }
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn editor_command_save_quit_from_insert_does_not_insert_cmdline() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.edit_kind = EditKind::Create;
    app.state.editor.vim = ViEditor::from_text("hello");

    app.on_key(key(KeyCode::Char('i'))).unwrap();
    assert_eq!(
        app.state.editor.vim.mode(),
        crate::tui::ratatui_vi::ViMode::Insert
    );
    assert!(!app.state.editor.vim.dirty());

    let actions = crate::app::command::run_command("editor_save_quit", &app.state);
    app.dispatch(actions).unwrap();

    assert_eq!(app.state.editor.vim.buffer().text(), "hello");
    assert_eq!(app.state.editor.save_on_success, SaveOnSuccess::Exit);

    let effect = app.effects.pop_front().unwrap();
    match effect {
        Effect::CreateMemo(info) => {
            assert_eq!(info.content, "hello");
        }
        other => panic!("unexpected cmd: {:?}", other),
    }
}

#[test]
fn editor_command_quit_from_insert_exits_when_not_dirty() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("hello");

    app.on_key(key(KeyCode::Char('i'))).unwrap();
    assert_eq!(
        app.state.editor.vim.mode(),
        crate::tui::ratatui_vi::ViMode::Insert
    );
    assert!(!app.state.editor.vim.dirty());

    let actions = crate::app::command::run_command("editor_quit", &app.state);
    app.dispatch(actions).unwrap();

    assert_eq!(app.state.editor.vim.buffer().text(), "hello");
    assert_eq!(app.state.global.screen, Screen::Workspace);
    assert_eq!(app.state.editor.presentation, EditorPresentation::Hidden);
}

#[test]
fn editor_insert_mode_inserts_question_mark_and_ctrl_h_opens_help() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("hello");

    app.on_key(key(KeyCode::Char('A'))).unwrap();
    assert_eq!(
        app.state.editor.vim.mode(),
        crate::tui::ratatui_vi::ViMode::Insert
    );

    app.on_key(key(KeyCode::Char('?'))).unwrap();
    assert_eq!(app.state.editor.vim.buffer().text(), "hello?");

    app.on_key(key_mod(KeyCode::Char('h'), KeyModifiers::CONTROL))
        .unwrap();
    assert!(matches!(
        app.state.global.overlays.top(),
        Some(Overlay::Help(_))
    ));
}

#[test]
fn editor_word_motions_w_and_e_move_within_line() {
    let mut app = app_for_test();
    show_editor(&mut app);
    app.state.editor.vim = ViEditor::from_text("hi there you");
    app.state.editor.vim.buffer_mut().set_cursor(0, 0);

    app.on_key(key(KeyCode::Char('w'))).unwrap();
    assert_eq!(app.state.editor.vim.buffer().cursor(), (0, 3));

    app.on_key(key(KeyCode::Char('e'))).unwrap();
    assert_eq!(app.state.editor.vim.buffer().cursor(), (0, 7));

    app.on_key(key(KeyCode::Char('e'))).unwrap();
    assert_eq!(app.state.editor.vim.buffer().cursor(), (0, 11));
}
