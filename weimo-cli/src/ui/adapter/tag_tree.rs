use crate::model::TreeMeta;
use crate::ui::state::UiState;

pub(crate) fn selected_tag_id(ui: &UiState) -> Option<String> {
    ui.main.tag_state.selected_id().cloned()
}

pub(crate) fn restore_highlight_to_selected_tag(ui: &mut UiState, selected_tag: &str) {
    let target = selected_tag.to_string();
    if ui
        .main
        .tag_state
        .selected_id()
        .is_some_and(|id| id == &target)
    {
        return;
    }

    let path = ui.main.tag_state.get_path(&target);
    for ancestor in path.iter().take(path.len().saturating_sub(1)) {
        ui.main.tag_state.expand(ancestor);
    }
    let _ = ui.main.tag_state.select_id(&target);
}

pub(crate) fn rebuild_from_meta(
    ui: &mut UiState,
    meta: Option<&TreeMeta>,
    keep_selected: Option<String>,
) {
    let Some(meta) = meta else {
        ui.main.tag_state.set_tree(None);
        return;
    };

    let tree = tag_tree_from_meta(meta);
    let mut new_state = crate::tui::ratatui_tree::TreeState::new(tree);
    init_expanded_tags_from_meta(meta, &mut new_state);

    if let Some(selected) = keep_selected {
        new_state.select_id(&selected);
    }

    ui.main.tag_state = new_state;
}

fn init_expanded_tags_from_meta(meta: &TreeMeta, state: &mut crate::tui::ratatui_tree::TreeState<String, ()>) {
    if !meta.children.is_empty() {
        state.expand(&meta.tag);
        for child in &meta.children {
            init_expanded_tags_from_meta(child, state);
        }
    }
}

fn tag_tree_from_meta(meta: &TreeMeta) -> crate::tui::ratatui_tree::TreeNode<String, ()> {
    let label = if meta.tag.is_empty() {
        "全部".to_string()
    } else {
        meta.label.clone()
    };
    let children = meta.children.iter().map(tag_tree_from_meta).collect();
    crate::tui::ratatui_tree::TreeNode::new(meta.tag.clone(), label, ()).children(children)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta_simple() -> TreeMeta {
        TreeMeta {
            label: "A".to_string(),
            tag: "a".to_string(),
            item_count: 1,
            children: vec![TreeMeta {
                label: "B".to_string(),
                tag: "b".to_string(),
                item_count: 1,
                children: vec![],
            }],
        }
    }

    #[test]
    fn rebuild_from_meta_initially_expands_expandable_nodes() {
        let mut ui = UiState::default();
        rebuild_from_meta(&mut ui, Some(&meta_simple()), Some("a".to_string()));

        assert!(ui.main.tag_state.is_expanded(&"a".to_string()));
        assert_eq!(ui.main.tag_state.rows_count(), 2);
    }

    #[test]
    fn rebuild_from_meta_none_clears_tree_and_rows() {
        let mut ui = UiState::default();
        rebuild_from_meta(&mut ui, Some(&meta_simple()), Some("a".to_string()));
        assert!(ui.main.tag_state.rows_count() > 0);

        rebuild_from_meta(&mut ui, None, None);
        assert!(ui.main.tag_state.selected_id().is_none());
        assert_eq!(ui.main.tag_state.rows_count(), 0);
    }

    #[test]
    fn restore_highlight_to_selected_tag_expands_ancestors_and_selects_target() {
        let meta = TreeMeta {
            label: "全部".to_string(),
            tag: String::new(),
            item_count: 1,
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
        };
        let mut ui = UiState::default();
        rebuild_from_meta(&mut ui, Some(&meta), Some(String::new()));

        assert!(ui.main.tag_state.collapse(&"docs".to_string()));
        assert_eq!(ui.main.tag_state.selected_id(), Some(&"".to_string()));

        restore_highlight_to_selected_tag(&mut ui, "docs/search");

        assert!(ui.main.tag_state.is_expanded(&"docs".to_string()));
        assert_eq!(
            ui.main.tag_state.selected_id(),
            Some(&"docs/search".to_string())
        );
    }
}
