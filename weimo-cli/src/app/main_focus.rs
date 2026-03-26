use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use super::{Action, App, Focus};

impl App {
    pub(crate) fn on_key_memo_search(&mut self, key: KeyEvent) -> Result<()> {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        match key.code {
            KeyCode::Esc => {
                self.clear_pending_g();
                self.cancel_memo_search_editing();
            }
            KeyCode::Enter => {
                self.clear_pending_g();
                self.apply_memo_search();
            }
            KeyCode::Backspace => {
                self.clear_pending_g();
                self.state.main.memo_search.draft.pop();
            }
            KeyCode::Char(ch)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::META) =>
            {
                self.clear_pending_g();
                self.state.main.memo_search.draft.push(ch);
            }
            _ => {}
        }

        Ok(())
    }

    pub(crate) fn on_key_tags(&mut self, key: KeyEvent) -> Result<()> {
        if is_blocked_vertical_arrow(key) {
            return Ok(());
        }

        if self.ui.main.tag_state.is_search_active() {
            let Some(ev) = self.ui.main.tag_state.handle_default_key(key) else {
                return Ok(());
            };
            if matches!(ev, ratatui_tree::TreeEvent::Activated { .. }) {
                self.select_tag()?;
                self.state.main.focus = Focus::MemoList;
            }
            return Ok(());
        }

        let km = &self.config.keymap.screen.main;
        if km.focus_memos.matches_any_chord(key) {
            self.state.main.focus = Focus::MemoList;
            return Ok(());
        }

        let Some(ev) = self.ui.main.tag_state.handle_default_key(key) else {
            return Ok(());
        };
        if matches!(ev, ratatui_tree::TreeEvent::Activated { .. }) {
            self.select_tag()?;
            self.state.main.focus = Focus::MemoList;
        }
        Ok(())
    }

    pub(crate) fn on_key_memos(&mut self, key: KeyEvent) -> Result<()> {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        if matches!(key.code, KeyCode::Char('/')) && key.modifiers.is_empty() {
            self.clear_pending_g();
            self.open_memo_search();
            return Ok(());
        }

        let km = self.config.keymap.main.memos.clone();
        if let Some(ch) = km.jump_top.repeated_double_press_chord()
            && ch.matches(key)
        {
            use std::time::{Duration, Instant};

            self.handle_double_g(Instant::now(), Duration::from_millis(400), |app| {
                let _ = app.select_loaded_memo_row(0);
            });
            return Ok(());
        }

        if km.jump_bottom.matches_any_chord(key) {
            self.clear_pending_g();
            let len = self.state.main.memos.len();
            if len == 0 {
                return Ok(());
            }
            let _ = self.select_loaded_memo_row(len - 1);
            return Ok(());
        }

        if km.jump_top.matches_any_chord(key) {
            self.clear_pending_g();
            let _ = self.select_loaded_memo_row(0);
            return Ok(());
        }

        if km.page_up.matches_any_chord(key) || km.page_down.matches_any_chord(key) {
            self.clear_pending_g();
            let len = self.state.main.memos.len();
            if len == 0 {
                return Ok(());
            }
            let cur = self.state.main.selected_memo_row.unwrap_or(0).min(len - 1);
            let step = (self.layout.main.memo_list_visible_rows as usize)
                .saturating_sub(1)
                .max(1);
            let next = if km.page_up.matches_any_chord(key) {
                cur.saturating_sub(step)
            } else {
                (cur + step).min(len - 1)
            };
            let _ = self.select_loaded_memo_row(next);
            return Ok(());
        }

        if km.up.matches_any_chord(key) {
            self.clear_pending_g();
            self.memos_prev();
            return Ok(());
        }

        if km.down.matches_any_chord(key) {
            self.clear_pending_g();
            self.memos_next();
            return Ok(());
        }

        if km.open_preview.matches_any_chord(key) {
            self.clear_pending_g();
            let id = self
                .state
                .main
                .selected_memo_row
                .and_then(|i| self.state.main.memos.get(i).map(|m| m.id));
            let Some(id) = id else {
                return Ok(());
            };
            self.dispatch([Action::OpenMemoPreview(id)])?;
            return Ok(());
        }

        if km.focus_tags.matches_any_chord(key) {
            self.clear_pending_g();
            self.state.main.focus = Focus::Sidebar;
            return Ok(());
        }

        self.clear_pending_g();
        Ok(())
    }
}

fn is_blocked_vertical_arrow(key: KeyEvent) -> bool {
    key.kind == KeyEventKind::Press
        && key.modifiers.is_empty()
        && matches!(key.code, KeyCode::Up | KeyCode::Down)
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEventKind, KeyEventState, KeyModifiers};
    use url::Url;

    use crate::api::ApiClient;
    use crate::app::{App, MemoListEntry, PreviewPresentation};
    use crate::config;
    use crate::keymap::KeyBindings;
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
        KeyEvent {
            code,
            modifiers: KeyModifiers::empty(),
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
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
}
