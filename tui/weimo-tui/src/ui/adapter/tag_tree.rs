use crate::model::TreeMeta;
use crate::ui::state::UiState;

pub(crate) fn selected_tag_id(ui: &UiState) -> Option<String> {
    ui.main.tag_state.selected_id().cloned()
}

pub(crate) fn rebuild_from_meta(
    ui: &mut UiState,
    meta: Option<&TreeMeta>,
    keep_selected: Option<String>,
) {
    ui.main.tag_tree = meta.map(tag_tree_from_meta);
    let Some(tree) = ui.main.tag_tree.as_ref() else {
        ui.main.tag_state.set_tree(None);
        return;
    };

    let mut new_state = ratatui_tree::TreeWidget::new(tree.clone());
    if let Some(meta) = meta {
        init_expanded_tags_from_meta(meta, &mut new_state);
    }

    if let Some(selected) = keep_selected {
        new_state.select_id(&selected);
    }

    ui.main.tag_state = new_state;
}

fn init_expanded_tags_from_meta(meta: &TreeMeta, state: &mut ratatui_tree::TreeWidget<String, ()>) {
    if !meta.children.is_empty() {
        state.expand(&meta.tag);
        for child in &meta.children {
            init_expanded_tags_from_meta(child, state);
        }
    }
}

fn tag_tree_from_meta(meta: &TreeMeta) -> ratatui_tree::TreeNode<String, ()> {
    let label = if meta.tag.is_empty() {
        "全部".to_string()
    } else {
        meta.label.clone()
    };
    let children = meta.children.iter().map(tag_tree_from_meta).collect();
    ratatui_tree::TreeNode::new(meta.tag.clone(), label, ()).children(children)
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
        assert!(ui.main.tag_tree.is_none());
        assert_eq!(ui.main.tag_state.rows_count(), 0);
    }
}
