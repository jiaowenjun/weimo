use std::collections::HashSet;

use crate::model::{TreeIndex, flatten_visible};
use crate::{TreeWidget, TreeNode};

fn collect_ids(state: &TreeWidget<&'static str, ()>) -> Vec<&'static str> {
    let mut ids = Vec::new();
    state.for_each_row(|id, _, _, _| ids.push(id));
    ids
}

fn simple_tree() -> TreeNode<&'static str, ()> {
    TreeNode::new("a", "A", ()).children(vec![
        TreeNode::new("b", "B", ()).children(vec![TreeNode::new("c", "C", ())]),
    ])
}

#[test]
fn index_build_sets_parent_and_children() {
    let tree = simple_tree();
    let index = TreeIndex::build(&tree);
    assert_eq!(index.parent_of(&"a"), None);
    assert_eq!(index.parent_of(&"b"), Some("a"));
    assert_eq!(index.parent_of(&"c"), Some("b"));
    assert_eq!(index.first_child_of(&"a"), Some("b"));
    assert_eq!(index.first_child_of(&"b"), Some("c"));
}

#[test]
fn flatten_visible_hides_collapsed_subtree() {
    let tree = simple_tree();
    let mut expanded = HashSet::new();
    expanded.insert("a");
    let out = flatten_visible(Some(&tree), &expanded);
    assert_eq!(out.iter().map(|r| r.id).collect::<Vec<_>>(), vec!["a", "b"]);

    expanded.insert("b");
    let out = flatten_visible(Some(&tree), &expanded);
    assert_eq!(
        out.iter().map(|r| r.id).collect::<Vec<_>>(),
        vec!["a", "b", "c"]
    );
}

#[test]
fn rebuild_visible_falls_back_to_visible_ancestor() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);
    state.expand(&"a");
    state.expand(&"b");
    state.refresh();
    assert_eq!(collect_ids(&state), vec!["a", "b", "c"]);
    assert_eq!(state.selected_id(), Some(&"a"));
}

#[test]
fn right_expands_when_collapsed() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);
    let event = state.right();
    assert!(state.is_expanded(&"a"));
    assert!(matches!(
        event,
        Some(crate::TreeEvent::ExpandedChanged {
            id: "a",
            expanded: true
        })
    ));
}

#[test]
fn right_selects_first_child_when_expanded() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);
    state.expand(&"a");
    state.refresh();
    let event = state.right();
    assert_eq!(state.selected_id(), Some(&"b"));
    assert!(matches!(
        event,
        Some(crate::TreeEvent::SelectionChanged { id: "b" })
    ));
}

#[test]
fn left_collapses_when_expanded() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);
    state.expand(&"a");
    state.refresh();
    let event = state.left();
    assert!(!state.is_expanded(&"a"));
    assert!(matches!(
        event,
        Some(crate::TreeEvent::ExpandedChanged {
            id: "a",
            expanded: false
        })
    ));
}

#[test]
fn expand_collapse_methods_work() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);

    assert!(!state.is_expanded(&"a"));
    assert!(state.expand(&"a"));
    assert!(state.is_expanded(&"a"));
    assert!(!state.expand(&"a"));

    assert!(state.collapse(&"a"));
    assert!(!state.is_expanded(&"a"));
    assert!(!state.collapse(&"a"));
}

#[test]
fn toggle_expand_method_works() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);

    assert!(!state.is_expanded(&"a"));
    state.toggle_expand(&"a");
    assert!(state.is_expanded(&"a"));
    state.toggle_expand(&"a");
    assert!(!state.is_expanded(&"a"));
}

#[test]
fn expand_all_works() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);
    state.expand_all();
    assert!(state.is_expanded(&"a"));
    assert!(state.is_expanded(&"b"));
}

#[test]
fn collapse_all_works() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);
    state.expand_all();
    state.collapse_all();
    assert!(!state.is_expanded(&"a"));
    assert!(!state.is_expanded(&"b"));
}

#[test]
fn select_id_works() {
    let tree = simple_tree();
    let mut state = TreeWidget::new(tree);
    state.expand(&"a");
    state.expand(&"b");

    assert!(state.select_id(&"b"));
    assert_eq!(state.selected_id(), Some(&"b"));

    assert!(!state.select_id(&"nonexistent"));
}
