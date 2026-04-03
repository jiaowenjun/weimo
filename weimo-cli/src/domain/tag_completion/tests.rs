use crate::model::TreeMeta;

use super::accept::{applied_cursor_col_byte, apply_suggestion};
use super::*;

fn sample_meta() -> TreeMeta {
    TreeMeta {
        label: "全部".to_string(),
        tag: String::new(),
        item_count: 5,
        children: vec![
            TreeMeta {
                label: "docs".to_string(),
                tag: "docs".to_string(),
                item_count: 3,
                children: vec![
                    TreeMeta {
                        label: "search".to_string(),
                        tag: "docs/search".to_string(),
                        item_count: 2,
                        children: vec![],
                    },
                    TreeMeta {
                        label: "series".to_string(),
                        tag: "docs/series".to_string(),
                        item_count: 1,
                        children: vec![TreeMeta {
                            label: "leaf".to_string(),
                            tag: "docs/series/leaf".to_string(),
                            item_count: 1,
                            children: vec![],
                        }],
                    },
                    TreeMeta {
                        label: "setup".to_string(),
                        tag: "docs/setup".to_string(),
                        item_count: 1,
                        children: vec![],
                    },
                ],
            },
            TreeMeta {
                label: "design".to_string(),
                tag: "design".to_string(),
                item_count: 2,
                children: vec![],
            },
        ],
    }
}

#[test]
fn suggests_top_level_tags_from_hash_prefix() {
    let session = session_for_cursor(&sample_meta(), &["#d".to_string()], (0, 2)).unwrap();

    assert_eq!(session.parent_tag, "");
    assert_eq!(session.current_prefix, "d");
    assert_eq!(session.replace_start_col_byte, 1);
    assert_eq!(session.replace_end_col_byte, 2);
    assert_eq!(
        session
            .suggestions
            .iter()
            .map(|item| item.label.as_str())
            .collect::<Vec<_>>(),
        vec!["docs", "design"]
    );
}

#[test]
fn suggests_children_after_slash() {
    let session = session_for_cursor(
        &sample_meta(),
        &["#docs/s".to_string()],
        (0, "#docs/s".len()),
    )
    .unwrap();

    assert_eq!(session.parent_tag, "docs");
    assert_eq!(session.current_prefix, "s");
    assert_eq!(session.replace_start_col_byte, "#docs/".len());
    assert_eq!(session.replace_end_col_byte, "#docs/s".len());
    assert_eq!(
        session
            .suggestions
            .iter()
            .map(|item| item.label.as_str())
            .collect::<Vec<_>>(),
        vec!["search", "series", "setup"]
    );
}

#[test]
fn suggests_current_segment_in_second_tag() {
    let session = session_for_cursor(
        &sample_meta(),
        &["#docs #des".to_string()],
        (0, "#docs #des".len()),
    )
    .unwrap();

    assert_eq!(session.parent_tag, "");
    assert_eq!(session.current_prefix, "des");
    assert_eq!(session.replace_start_col_byte, "#docs #".len());
    assert_eq!(session.replace_end_col_byte, "#docs #des".len());
    assert_eq!(session.suggestions.len(), 1);
    assert_eq!(session.suggestions[0].label, "design");
}

#[test]
fn completion_is_only_active_on_last_line() {
    assert!(
        session_for_cursor(
            &sample_meta(),
            &["#docs".to_string(), "#des".to_string()],
            (0, "#docs".len()),
        )
        .is_none()
    );
}

#[test]
fn child_completion_requires_exact_parent_match() {
    assert!(
        session_for_cursor(&sample_meta(), &["#do/".to_string()], (0, "#do/".len()),).is_none()
    );
}

#[test]
fn apply_suggestion_replaces_only_current_segment() {
    let line = "#docs/se/leaf";
    let session =
        session_for_cursor(&sample_meta(), &[line.to_string()], (0, "#docs/se".len())).unwrap();
    let next = apply_suggestion(line, &session, &session.suggestions[0]);

    assert_eq!(next, "#docs/search/leaf");
    assert_eq!(
        applied_cursor_col_byte(&session, &session.suggestions[0]),
        "#docs/search".len()
    );
}

#[test]
fn accept_suggestion_appends_slash_for_nodes_with_children() {
    let line = "#do";
    let session = session_for_cursor(&sample_meta(), &[line.to_string()], (0, line.len())).unwrap();

    let accepted = accept_suggestion(line, &session, &session.suggestions[0]);

    assert_eq!(accepted.line, "#docs/");
    assert_eq!(accepted.cursor_col_byte, "#docs/".len());
}

#[test]
fn accept_suggestion_reuses_existing_child_separator() {
    let line = "#docs/seri/leaf";
    let session =
        session_for_cursor(&sample_meta(), &[line.to_string()], (0, "#docs/seri".len())).unwrap();
    let suggestion = session
        .suggestions
        .iter()
        .find(|item| item.label == "series")
        .unwrap();

    let accepted = accept_suggestion(line, &session, suggestion);

    assert_eq!(accepted.line, "#docs/series/leaf");
    assert_eq!(accepted.cursor_col_byte, "#docs/series/".len());
}

#[test]
fn accept_space_after_trailing_slash_replaces_slash_with_space() {
    let line = "#docs/";
    let session = session_for_cursor(&sample_meta(), &[line.to_string()], (0, line.len())).unwrap();

    let accepted = accept_space_after_trailing_slash(line, &session).unwrap();

    assert_eq!(accepted.line, "#docs ");
    assert_eq!(accepted.cursor_col_byte, "#docs ".len());
}

#[test]
fn accept_space_after_trailing_slash_ignores_non_trailing_prefix_input() {
    let line = "#docs/se";
    let session = session_for_cursor(&sample_meta(), &[line.to_string()], (0, line.len())).unwrap();

    assert!(accept_space_after_trailing_slash(line, &session).is_none());
}

#[test]
fn exact_leaf_match_at_segment_end_does_not_keep_completion_active() {
    assert!(
        session_for_cursor(
            &sample_meta(),
            &["#docs/search".to_string()],
            (0, "#docs/search".len()),
        )
        .is_none()
    );
}

#[test]
fn exact_top_level_leaf_match_at_segment_end_does_not_keep_completion_active() {
    assert!(
        session_for_cursor(
            &sample_meta(),
            &["#design".to_string()],
            (0, "#design".len()),
        )
        .is_none()
    );
}

#[test]
fn exact_non_leaf_match_at_segment_end_keeps_completion_active() {
    let session = session_for_cursor(
        &sample_meta(),
        &["#docs/series".to_string()],
        (0, "#docs/series".len()),
    )
    .unwrap();

    assert_eq!(session.suggestions.len(), 1);
    assert_eq!(session.suggestions[0].label, "series");
    assert!(session.suggestions[0].has_children);
}
