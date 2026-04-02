use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::test_support::{app_for_test, key, key_mod, show_editor};
use crate::application::command::MemoPayload;
use crate::application::{CommandResult, CommandToken};
use crate::model::TreeMeta;

use super::*;

mod core;
mod editor;
mod preview;
mod tags;

fn move_command_selection_to(app: &mut App, target: &str, next_key: KeyEvent) {
    let steps = app
        .state
        .global
        .command_dock
        .palette
        .filtered_indices()
        .len()
        .max(1);
    for _ in 0..steps {
        if app
            .state
            .global
            .command_dock
            .palette
            .selected_id()
            .is_some_and(|id| id == target)
        {
            return;
        }
        app.dispatch([Action::CommandDockHandle(next_key)]).unwrap();
    }
    panic!("command not found in dock: {target}");
}

fn setup_simple_tag_tree(app: &mut App) {
    let meta = TreeMeta {
        label: "A".to_string(),
        tag: "a".to_string(),
        item_count: 1,
        children: vec![TreeMeta {
            label: "B".to_string(),
            tag: "b".to_string(),
            item_count: 1,
            children: vec![],
        }],
    };
    app.state.main.tag_meta = Some(meta);
    app.rebuild_tag_tree(Some("a".to_string()));
}

fn fill_loaded_memos(app: &mut App, ids: &[MemoId]) {
    app.state.main.memo_ids_all = ids.to_vec();
    app.state.main.memos_loaded = ids.len();
    app.state.main.memos = ids
        .iter()
        .map(|&id| MemoListEntry {
            id,
            date: String::new(),
            preview: String::new(),
        })
        .collect();
    for &id in ids {
        app.state.main.memo_cache.insert(
            id,
            Memo {
                id,
                ct: String::new(),
                mt: String::new(),
                tags: vec![],
                content: format!("memo {}", id),
            },
        );
    }
    app.state.main.selected_memo_row = Some(0);
    app.ui.main.memos_state.select(Some(0));
    app.sync_selected_memo_with_selected_row();
}
