use anyhow::Result;
use crossterm::event::KeyEvent;

use super::super::{Action, App, Focus};

pub(crate) fn on_key(app: &mut App, key: KeyEvent) -> Result<()> {
    if app.preprocess_workspace_key(key)? {
        return Ok(());
    }

    if let Some(shortcut) = translate_main_screen_shortcut(app, key) {
        return app.apply_main_screen_shortcut(shortcut);
    }

    app.route_workspace_focus_key(key)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MainScreenShortcut {
    Quit,
    ToggleSidebar,
    SelectTag,
    FocusMemos,
    RefreshAll,
    StartCreateMemo,
    StartEditMemo,
    PromptDeleteSelected,
    Logout,
}

fn translate_main_screen_shortcut(app: &App, key: KeyEvent) -> Option<MainScreenShortcut> {
    let km = &app.config.keymap.screen.main;
    if km.quit.matches_any_chord(key) {
        Some(MainScreenShortcut::Quit)
    } else if km.toggle_sidebar.matches_any_chord(key) {
        Some(MainScreenShortcut::ToggleSidebar)
    } else if km.select_tag.matches_any_chord(key) {
        Some(MainScreenShortcut::SelectTag)
    } else if km.focus_memos.matches_any_chord(key) {
        Some(MainScreenShortcut::FocusMemos)
    } else if km.refresh.matches_any_chord(key) {
        Some(MainScreenShortcut::RefreshAll)
    } else if km.new_memo.matches_any_chord(key) {
        Some(MainScreenShortcut::StartCreateMemo)
    } else if km.edit_memo.matches_any_chord(key) {
        Some(MainScreenShortcut::StartEditMemo)
    } else if km.delete_memo.matches_any_chord(key) {
        Some(MainScreenShortcut::PromptDeleteSelected)
    } else if km.logout.matches_any_chord(key) {
        Some(MainScreenShortcut::Logout)
    } else {
        None
    }
}

impl App {
    fn apply_main_screen_shortcut(&mut self, shortcut: MainScreenShortcut) -> Result<()> {
        match shortcut {
            MainScreenShortcut::Quit => {
                self.state.global.should_quit = true;
            }
            MainScreenShortcut::ToggleSidebar => {
                self.dispatch([Action::ToggleSidebar])?;
            }
            MainScreenShortcut::SelectTag => {
                self.dispatch([Action::SelectTag])?;
            }
            MainScreenShortcut::FocusMemos => {
                if self.state.main.focus == Focus::Sidebar {
                    self.restore_tag_highlight_to_selected();
                }
                self.focus_memo_list();
            }
            MainScreenShortcut::RefreshAll => {
                self.refresh_all()?;
            }
            MainScreenShortcut::StartCreateMemo => {
                self.start_create_memo();
            }
            MainScreenShortcut::StartEditMemo => {
                if self.state.main.memo.is_none() {
                    let _ = self.open_selected_memo();
                }
                self.start_edit_memo();
            }
            MainScreenShortcut::PromptDeleteSelected => {
                self.prompt_delete_selected();
            }
            MainScreenShortcut::Logout => {
                self.logout();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyCode;

    use crate::app::Effect;
    use crate::app::MemoListEntry;
    use crate::app::test_support::{app_for_test, key};
    use crate::model::TreeMeta;

    use super::*;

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
    fn memo_list_screen_route_preserves_double_g_navigation() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::MemoList;
        fill_memos(&mut app, 20);
        app.state.main.selected_memo_row = Some(7);
        app.ui.main.memos_state.select(Some(7));

        on_key(&mut app, key(KeyCode::Char('g'))).unwrap();
        assert_eq!(app.state.main.selected_memo_row, Some(7));

        on_key(&mut app, key(KeyCode::Char('g'))).unwrap();
        assert_eq!(app.state.main.selected_memo_row, Some(0));
        assert!(app.state.main.pending_g_at.is_none());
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
