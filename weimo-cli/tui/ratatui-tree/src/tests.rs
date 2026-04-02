use std::collections::HashSet;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::ratatui_tree::model::{TreeIndex, flatten_visible};
use crate::tui::ratatui_tree::{TreeNode, TreeState};

fn collect_ids(state: &TreeState<&'static str, ()>) -> Vec<&'static str> {
    let mut ids = Vec::new();
    state.for_each_row(|id, _, _, _| ids.push(id));
    ids
}

fn simple_tree() -> TreeNode<&'static str, ()> {
    TreeNode::new("a", "A", ()).children(vec![
        TreeNode::new("b", "B", ()).children(vec![TreeNode::new("c", "C", ())]),
    ])
}

fn siblings_tree() -> TreeNode<&'static str, ()> {
    TreeNode::new("root", "Root", ()).children(vec![
        TreeNode::new("a", "A", ()).children(vec![
            TreeNode::new("a1", "A1", ()),
            TreeNode::new("a2", "A2", ()),
            TreeNode::new("a3", "A3", ()),
        ]),
        TreeNode::new("b", "B", ()),
        TreeNode::new("c", "C", ()),
    ])
}

fn chinese_tree() -> TreeNode<&'static str, ()> {
    TreeNode::new("root", "全部", ()).children(vec![
        TreeNode::new("refresh", "刷新", ()),
        TreeNode::new("docs", "文档", ()).children(vec![TreeNode::new("search", "全文搜索", ())]),
    ])
}

fn initials_path_tree() -> TreeNode<&'static str, ()> {
    TreeNode::new("root", "全部", ()).children(vec![TreeNode::new("ji", "记", ()).children(vec![
        TreeNode::new("wen", "文", ()).children(vec![TreeNode::new("ji2", "籍", ())]),
    ])])
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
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
fn index_build_sets_sibling_links() {
    let tree = siblings_tree();
    let index = TreeIndex::build(&tree);

    assert_eq!(index.prev_sibling_of(&"b"), Some("a"));
    assert_eq!(index.next_sibling_of(&"b"), Some("c"));
    assert_eq!(index.prev_sibling_of(&"a2"), Some("a1"));
    assert_eq!(index.next_sibling_of(&"a2"), Some("a3"));
    assert_eq!(index.prev_sibling_of(&"a"), None);
    assert_eq!(index.next_sibling_of(&"c"), None);
    assert_eq!(index.next_sibling_of(&"root"), None);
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
    let mut state = TreeState::new(tree);
    state.expand(&"a");
    state.expand(&"b");
    state.refresh();
    assert_eq!(collect_ids(&state), vec!["a", "b", "c"]);
    assert_eq!(state.selected_id(), Some(&"a"));
}

#[test]
fn collapsing_selected_subtree_falls_back_to_visible_ancestor() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"a");
    state.expand(&"b");
    state.select_id(&"c");

    assert!(state.collapse(&"b"));
    assert_eq!(collect_ids(&state), vec!["a", "b"]);
    assert_eq!(state.selected_id(), Some(&"b"));
}

#[test]
fn right_expands_when_collapsed() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);
    let event = state.right();
    assert!(state.is_expanded(&"a"));
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::ExpandedChanged {
            id: "a",
            expanded: true
        })
    ));
}

#[test]
fn right_selects_first_child_when_expanded() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"a");
    state.refresh();
    let event = state.right();
    assert_eq!(state.selected_id(), Some(&"b"));
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::SelectionChanged { id: "b" })
    ));
}

#[test]
fn left_collapses_when_expanded() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"a");
    state.refresh();
    let event = state.left();
    assert!(!state.is_expanded(&"a"));
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::ExpandedChanged {
            id: "a",
            expanded: false
        })
    ));
}

#[test]
fn expand_collapse_methods_work() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);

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
    let mut state = TreeState::new(tree);

    assert!(!state.is_expanded(&"a"));
    state.toggle_expand(&"a");
    assert!(state.is_expanded(&"a"));
    state.toggle_expand(&"a");
    assert!(!state.is_expanded(&"a"));
}

#[test]
fn expand_all_works() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);
    state.expand_all();
    assert!(state.is_expanded(&"a"));
    assert!(state.is_expanded(&"b"));
}

#[test]
fn toggle_all_expand_collapses_after_manual_full_expansion() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"a");
    state.expand(&"b");

    state.toggle_all_expand();

    assert!(state.is_expanded(&"a"));
    assert!(!state.is_expanded(&"b"));
    assert_eq!(collect_ids(&state), vec!["a", "b"]);
}

#[test]
fn collapse_all_works() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);
    state.expand_all();
    state.collapse_all();
    assert!(!state.is_expanded(&"a"));
    assert!(!state.is_expanded(&"b"));
}

#[test]
fn select_id_works() {
    let tree = simple_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"a");
    state.expand(&"b");

    assert!(state.select_id(&"b"));
    assert_eq!(state.selected_id(), Some(&"b"));

    assert!(!state.select_id(&"nonexistent"));
}

#[test]
fn next_sibling_moves_within_same_parent() {
    let tree = siblings_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"root");
    state.expand(&"a");
    state.select_id(&"a2");

    let event = state.next_sibling();

    assert_eq!(state.selected_id(), Some(&"a3"));
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::SelectionChanged { id: "a3" })
    ));
}

#[test]
fn prev_sibling_moves_within_same_parent() {
    let tree = siblings_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"root");
    state.expand(&"a");
    state.select_id(&"a2");

    let event = state.prev_sibling();

    assert_eq!(state.selected_id(), Some(&"a1"));
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::SelectionChanged { id: "a1" })
    ));
}

#[test]
fn sibling_navigation_stops_at_edges_and_root() {
    let tree = siblings_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"root");
    state.expand(&"a");

    state.select_id(&"a1");
    assert_eq!(state.prev_sibling(), None);
    assert_eq!(state.selected_id(), Some(&"a1"));

    state.select_id(&"c");
    assert_eq!(state.next_sibling(), None);
    assert_eq!(state.selected_id(), Some(&"c"));

    state.select_id(&"root");
    assert_eq!(state.prev_sibling(), None);
    assert_eq!(state.next_sibling(), None);
    assert_eq!(state.selected_id(), Some(&"root"));
}

#[test]
fn handle_default_key_supports_uppercase_sibling_navigation() {
    let tree = siblings_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"root");
    state.expand(&"a");
    state.select_id(&"a2");

    let event = state.handle_default_key(KeyEvent::new(KeyCode::Char('J'), KeyModifiers::NONE));
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::SelectionChanged { id: "a3" })
    ));
    assert_eq!(state.selected_id(), Some(&"a3"));

    let event = state.handle_default_key(KeyEvent::new(KeyCode::Char('K'), KeyModifiers::NONE));
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::SelectionChanged { id: "a2" })
    ));
    assert_eq!(state.selected_id(), Some(&"a2"));
}

#[test]
fn handle_default_key_uses_jk_for_vertical_navigation() {
    let tree = siblings_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"root");
    state.select_id(&"b");

    let event = state.handle_default_key(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE));
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::SelectionChanged { id: "a" })
    ));
    assert_eq!(state.selected_id(), Some(&"a"));

    let event = state.handle_default_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
    assert!(event.is_none());
    assert_eq!(state.selected_id(), Some(&"a"));
}

#[test]
fn slash_enters_search_mode() {
    let tree = siblings_tree();
    let mut state = TreeState::new(tree);

    assert!(!state.is_search_active());
    assert_eq!(state.search_results_count(), 0);

    let event = state.handle_default_key(key(KeyCode::Char('/'), KeyModifiers::NONE));
    assert!(event.is_none());
    assert!(state.is_search_active());
    assert_eq!(state.search_query(), "");
}

#[test]
fn slash_becomes_query_text_when_search_is_active() {
    let tree = chinese_tree();
    let mut state = TreeState::new(tree);

    state.open_search();
    for ch in "qwss".chars() {
        state.search_input_char(ch);
    }
    assert_eq!(state.search_query(), "qwss");

    let event = state.handle_default_key(key(KeyCode::Char('/'), KeyModifiers::NONE));

    assert!(event.is_none());
    assert!(state.is_search_active());
    assert_eq!(state.search_query(), "qwss/");
}

#[test]
fn search_matches_chinese_full_pinyin_and_initials() {
    let tree = chinese_tree();
    let mut state = TreeState::new(tree);

    state.open_search();
    for ch in "刷新".chars() {
        state.search_input_char(ch);
    }
    assert_eq!(state.search_results_count(), 1);
    state.cancel_search();

    state.open_search();
    for ch in "shuaxin".chars() {
        state.search_input_char(ch);
    }
    assert_eq!(state.search_results_count(), 1);
    state.cancel_search();

    state.open_search();
    for ch in "sx".chars() {
        state.search_input_char(ch);
    }
    assert_eq!(state.search_results_count(), 1);
    state.cancel_search();

    state.open_search();
    for ch in "s/x".chars() {
        state.search_input_char(ch);
    }
    assert_eq!(state.search_results_count(), 1);
}

#[test]
fn search_path_initials_with_separator_matches_compact_initials() {
    let tree = initials_path_tree();
    let mut state = TreeState::new(tree);

    state.open_search();
    for ch in "j/w/j".chars() {
        state.search_input_char(ch);
    }

    assert_eq!(state.search_results_count(), 1);
    let event = state.accept_search();
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::Activated { id: "ji2" })
    ));
}

#[test]
fn accepting_search_expands_path_selects_node_and_activates_it() {
    let tree = chinese_tree();
    let mut state = TreeState::new(tree);

    state.open_search();
    for ch in "qwss".chars() {
        state.search_input_char(ch);
    }

    let event = state.accept_search();

    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::Activated { id: "search" })
    ));
    assert_eq!(state.selected_id(), Some(&"search"));
    assert!(state.is_expanded(&"root"));
    assert!(state.is_expanded(&"docs"));
    assert!(!state.is_search_active());
}

#[test]
fn canceling_search_keeps_original_selection() {
    let tree = chinese_tree();
    let mut state = TreeState::new(tree);
    state.expand(&"root");
    state.select_id(&"refresh");

    state.open_search();
    for ch in "qwss".chars() {
        state.search_input_char(ch);
    }
    let event = state.handle_default_key(key(KeyCode::Esc, KeyModifiers::NONE));

    assert!(event.is_none());
    assert_eq!(state.selected_id(), Some(&"refresh"));
    assert!(!state.is_search_active());
}

#[test]
fn tab_does_not_move_search_selection() {
    let tree = siblings_tree();
    let mut state = TreeState::new(tree);

    state.open_search();
    state.search_input_char('a');

    let event = state.handle_default_key(key(KeyCode::Tab, KeyModifiers::NONE));

    assert!(event.is_none());
    let event = state.accept_search();
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::Activated { id: "a" })
    ));
}

#[test]
fn backtab_does_not_move_search_selection() {
    let tree = siblings_tree();
    let mut state = TreeState::new(tree);

    state.open_search();
    state.search_input_char('a');

    let event = state.handle_default_key(key(KeyCode::BackTab, KeyModifiers::SHIFT));

    assert!(event.is_none());
    let event = state.accept_search();
    assert!(matches!(
        event,
        Some(crate::tui::ratatui_tree::TreeEvent::Activated { id: "a" })
    ));
}
