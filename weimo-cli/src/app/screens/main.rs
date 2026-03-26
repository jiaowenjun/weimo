use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent};

use super::super::{App, Focus};

pub(crate) fn on_key(app: &mut App, key: KeyEvent) -> Result<()> {
    if app.state.main.focus == Focus::MemoList {
        let keep = app
            .config
            .keymap
            .main
            .memos
            .jump_top
            .repeated_double_press_chord()
            .map(|ch| ch.matches(key))
            .unwrap_or(false);
        if !keep {
            app.state.main.pending_g_at = None;
        }

        if app.state.main.memo_search.editing {
            return app.on_key_memo_search(key);
        }

        if matches!(key.code, KeyCode::Esc)
            && key.modifiers.is_empty()
            && app.state.main.memo_search.applied.is_some()
        {
            app.clear_memo_search();
            return Ok(());
        }
    }

    if app.state.main.focus == Focus::Sidebar && app.ui.main.tag_state.is_search_active() {
        return app.on_key_tags(key);
    }

    let km = &app.config.keymap.screen.main;
    if km.quit.matches_any_chord(key) {
        app.state.global.should_quit = true;
    } else if km.toggle_sidebar.matches_any_chord(key) {
        app.dispatch([crate::app::Action::ToggleSidebar])?;
    } else if km.select_tag.matches_any_chord(key) {
        app.dispatch([crate::app::Action::SelectTag])?;
    } else if km.focus_memos.matches_any_chord(key) {
        if app.state.main.focus == Focus::Sidebar {
            app.restore_tag_highlight_to_selected();
        }
        app.state.main.focus = Focus::MemoList;
    } else if km.refresh.matches_any_chord(key) {
        app.refresh_all()?;
    } else if km.new_memo.matches_any_chord(key) {
        app.start_create_memo();
    } else if km.edit_memo.matches_any_chord(key) {
        if app.state.main.memo.is_none() {
            let _ = app.open_selected_memo();
        }
        app.start_edit_memo();
    } else if km.delete_memo.matches_any_chord(key) {
        app.prompt_delete_selected();
    } else if km.logout.matches_any_chord(key) {
        app.logout();
    } else {
        match app.state.main.focus {
            Focus::Sidebar => app.on_key_tags(key)?,
            Focus::MemoList => app.on_key_memos(key)?,
            Focus::Preview => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEventKind, KeyEventState, KeyModifiers};
    use url::Url;

    use crate::api::ApiClient;
    use crate::app::Effect;
    use crate::config;
    use crate::model::TreeMeta;

    use super::*;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(
            api,
            config::AppConfig::default(),
            crate::app::AppState::default(),
        )
    }

    fn key(code: KeyCode) -> KeyEvent {
        key_with_modifiers(code, KeyModifiers::empty())
    }

    fn key_with_modifiers(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    fn setup_tag_tree(app: &mut App) {
        app.state.main.tag_meta = Some(TreeMeta {
            label: "全部".to_string(),
            tag: "".to_string(),
            item_count: 3,
            children: vec![
                TreeMeta {
                    label: "刷新".to_string(),
                    tag: "refresh".to_string(),
                    item_count: 1,
                    children: vec![],
                },
                TreeMeta {
                    label: "文档".to_string(),
                    tag: "docs".to_string(),
                    item_count: 1,
                    children: vec![TreeMeta {
                        label: "全文搜索".to_string(),
                        tag: "docs/search".to_string(),
                        item_count: 1,
                        children: vec![],
                    }],
                },
            ],
        });
        crate::ui::adapter::tag_tree::rebuild_from_meta(
            &mut app.ui,
            app.state.main.tag_meta.as_ref(),
            Some("refresh".to_string()),
        );
        app.state.main.focus = Focus::Sidebar;
    }

    #[test]
    fn tab_and_backtab_do_not_leave_tags() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::Sidebar;

        on_key(&mut app, key(KeyCode::Tab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::Sidebar);

        app.state.main.focus = Focus::Sidebar;
        on_key(&mut app, key(KeyCode::BackTab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::Sidebar);
    }

    #[test]
    fn esc_moves_from_tags_to_memos() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::Sidebar;

        on_key(&mut app, key(KeyCode::Esc)).unwrap();

        assert_eq!(app.state.main.focus, Focus::MemoList);
    }

    #[test]
    fn esc_from_tags_restores_highlight_to_selected_tag() {
        let mut app = app_for_test();
        setup_tag_tree(&mut app);
        app.state.main.selected_tag = "refresh".to_string();
        assert!(app.ui.main.tag_state.select_id(&"docs".to_string()));

        on_key(&mut app, key(KeyCode::Esc)).unwrap();

        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert_eq!(app.state.main.selected_tag, "refresh");
        assert_eq!(
            app.ui.main.tag_state.selected_id(),
            Some(&"refresh".to_string())
        );
        assert!(app.effects.is_empty());
    }

    #[test]
    fn tab_and_backtab_do_not_leave_memos() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::MemoList;

        on_key(&mut app, key(KeyCode::Tab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::MemoList);

        on_key(&mut app, key(KeyCode::BackTab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::MemoList);
    }

    #[test]
    fn r_enqueues_refresh_all() {
        let mut app = app_for_test();
        on_key(&mut app, key(KeyCode::Char('r'))).unwrap();
        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::RefreshAll => {}
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn l_logs_out_to_login_screen() {
        let mut app = app_for_test();
        app.state.global.screen = crate::app::Screen::Workspace;
        on_key(&mut app, key(KeyCode::Char('L'))).unwrap();
        assert_eq!(app.state.global.screen, crate::app::Screen::Login);
        assert!(app.state.global.status.is_empty());
    }

    #[test]
    fn tag_search_mode_swallows_main_screen_single_key_shortcuts() {
        let mut app = app_for_test();
        setup_tag_tree(&mut app);

        on_key(&mut app, key(KeyCode::Char('/'))).unwrap();
        assert!(app.ui.main.tag_state.is_search_active());

        on_key(&mut app, key(KeyCode::Char('r'))).unwrap();

        assert_eq!(app.ui.main.tag_state.search_query(), "r");
        assert!(app.effects.is_empty());
    }

    #[test]
    fn tag_search_enter_selects_tag_and_moves_focus_to_memos() {
        let mut app = app_for_test();
        setup_tag_tree(&mut app);

        on_key(&mut app, key(KeyCode::Char('/'))).unwrap();
        for ch in "qwss".chars() {
            on_key(&mut app, key(KeyCode::Char(ch))).unwrap();
        }

        on_key(&mut app, key(KeyCode::Enter)).unwrap();

        assert_eq!(app.state.main.selected_tag, "docs/search");
        assert_eq!(app.state.main.focus, Focus::MemoList);
        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::LoadMemoList { filter, reason } => {
                assert_eq!(filter.tag.as_deref(), Some("docs/search"));
                assert_eq!(reason, crate::app::MemoListLoadReason::TagChanged);
            }
            other => panic!("unexpected effect: {:?}", other),
        }
    }

    #[test]
    fn memo_search_editing_swallows_main_screen_single_key_shortcuts() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::MemoList;
        app.open_memo_search();

        on_key(&mut app, key(KeyCode::Char('r'))).unwrap();

        assert_eq!(app.state.main.memo_search.draft, "r");
        assert!(app.effects.is_empty());
    }

    #[test]
    fn esc_clears_applied_memo_search_before_focus_shortcut() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::MemoList;
        app.state.main.memo_search.applied = Some("axum".to_string());

        on_key(&mut app, key(KeyCode::Esc)).unwrap();

        assert!(app.state.main.memo_search.applied.is_none());
        match app.effects.pop_front() {
            Some(Effect::LoadMemoList { filter, reason }) => {
                assert_eq!(filter.text, None);
                assert_eq!(reason, crate::app::MemoListLoadReason::SearchCleared);
            }
            other => panic!("unexpected effect: {:?}", other),
        }
    }

    #[test]
    fn p_toggles_sidebar_visibility() {
        let mut app = app_for_test();

        on_key(&mut app, key(KeyCode::Char('p'))).unwrap();
        assert!(!app.state.main.sidebar_visible);

        on_key(&mut app, key(KeyCode::Char('p'))).unwrap();
        assert!(app.state.main.sidebar_visible);
        assert_eq!(app.state.main.focus, Focus::Sidebar);
    }

    #[test]
    fn hidden_sidebar_opens_tag_picker_on_t_and_still_ignores_tab_toggle() {
        let mut app = app_for_test();
        app.state.main.sidebar_visible = false;
        app.state.main.focus = Focus::MemoList;

        on_key(&mut app, key(KeyCode::Char('t'))).unwrap();
        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert!(app.state.global.overlays.has_tag_picker());

        on_key(&mut app, key(KeyCode::Tab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::MemoList);

        on_key(&mut app, key(KeyCode::BackTab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::MemoList);
    }

    #[test]
    fn t_focuses_tags_when_sidebar_is_visible() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::MemoList;

        on_key(&mut app, key(KeyCode::Char('t'))).unwrap();

        assert_eq!(app.state.main.focus, Focus::Sidebar);
        assert!(!app.state.global.overlays.has_tag_picker());
    }

    #[test]
    fn t_opens_tag_picker_when_sidebar_is_hidden() {
        let mut app = app_for_test();
        app.state.main.sidebar_visible = false;
        app.state.main.focus = Focus::MemoList;

        on_key(&mut app, key(KeyCode::Char('t'))).unwrap();

        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert!(app.state.global.overlays.has_tag_picker());
    }

    #[test]
    fn t_opens_tag_picker_when_sidebar_is_auto_hidden_by_width() {
        let mut app = app_for_test();
        app.layout.main.sidebar_allowed_by_width = false;
        app.state.main.sidebar_visible = true;
        app.state.main.focus = Focus::MemoList;

        on_key(&mut app, key(KeyCode::Char('t'))).unwrap();

        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert!(app.state.global.overlays.has_tag_picker());
    }
}
