use crate::model::TreeMeta;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCompletionSuggestion {
    pub label: String,
    pub full_tag: String,
    pub item_count: usize,
    pub has_children: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCompletionSession {
    pub row: usize,
    pub token_start_col_byte: usize,
    pub token_end_col_byte: usize,
    pub replace_start_col_byte: usize,
    pub replace_end_col_byte: usize,
    pub parent_tag: String,
    pub current_prefix: String,
    pub suggestions: Vec<TagCompletionSuggestion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedTagCompletion {
    pub line: String,
    pub cursor_col_byte: usize,
}

pub fn session_for_cursor(
    meta: &TreeMeta,
    lines: &[String],
    cursor_pos: (usize, usize),
) -> Option<TagCompletionSession> {
    let (row, cursor_col_byte) = cursor_pos;
    if lines.is_empty() || row != lines.len().saturating_sub(1) {
        return None;
    }

    let line = lines.get(row)?;
    let cursor_col_byte = cursor_col_byte.min(line.len());
    let token_start_col_byte = find_token_start_col_byte(line, cursor_col_byte)?;
    let token_end_col_byte = find_token_end_col_byte(line, cursor_col_byte);
    if token_start_col_byte >= token_end_col_byte {
        return None;
    }

    let token = &line[token_start_col_byte..token_end_col_byte];
    if !token.starts_with('#') {
        return None;
    }

    let body_start_col_byte = token_start_col_byte.saturating_add('#'.len_utf8());
    if cursor_col_byte < body_start_col_byte {
        return None;
    }

    let body_before_cursor = &line[body_start_col_byte..cursor_col_byte];
    let (parent_tag, current_prefix, replace_start_col_byte) =
        split_parent_and_prefix(body_before_cursor, body_start_col_byte)?;

    let suffix = &line[cursor_col_byte..token_end_col_byte];
    let next_separator = suffix.find('/').unwrap_or(suffix.len());
    let replace_end_col_byte = cursor_col_byte.saturating_add(next_separator);

    let parent_node = find_node(meta, &parent_tag)?;
    let suggestions: Vec<TagCompletionSuggestion> = parent_node
        .children
        .iter()
        .filter(|child| child.label.starts_with(&current_prefix))
        .map(|child| TagCompletionSuggestion {
            label: child.label.clone(),
            full_tag: child.tag.clone(),
            item_count: child.item_count,
            has_children: !child.children.is_empty(),
        })
        .collect();

    if suggestions.is_empty() {
        return None;
    }

    if cursor_col_byte == replace_end_col_byte
        && suggestions.len() == 1
        && suggestions[0].label == current_prefix
        && !suggestions[0].has_children
    {
        return None;
    }

    Some(TagCompletionSession {
        row,
        token_start_col_byte,
        token_end_col_byte,
        replace_start_col_byte,
        replace_end_col_byte,
        parent_tag,
        current_prefix,
        suggestions,
    })
}

pub fn apply_suggestion(
    line: &str,
    session: &TagCompletionSession,
    suggestion: &TagCompletionSuggestion,
) -> String {
    let mut out = String::with_capacity(
        line.len()
            .saturating_sub(
                session
                    .replace_end_col_byte
                    .saturating_sub(session.replace_start_col_byte),
            )
            .saturating_add(suggestion.label.len()),
    );
    out.push_str(&line[..session.replace_start_col_byte]);
    out.push_str(&suggestion.label);
    out.push_str(&line[session.replace_end_col_byte..]);
    out
}

pub fn accept_suggestion(
    line: &str,
    session: &TagCompletionSession,
    suggestion: &TagCompletionSuggestion,
) -> AcceptedTagCompletion {
    let mut line = apply_suggestion(line, session, suggestion);
    let mut cursor_col_byte = applied_cursor_col_byte(session, suggestion);

    if suggestion.has_children {
        if line[cursor_col_byte..].starts_with('/') {
            cursor_col_byte = cursor_col_byte.saturating_add(1);
        } else {
            line.insert(cursor_col_byte, '/');
            cursor_col_byte = cursor_col_byte.saturating_add(1);
        }
    }

    AcceptedTagCompletion {
        line,
        cursor_col_byte,
    }
}

pub fn accept_space_after_trailing_slash(
    line: &str,
    session: &TagCompletionSession,
) -> Option<AcceptedTagCompletion> {
    if !session.current_prefix.is_empty()
        || session.replace_start_col_byte != session.replace_end_col_byte
        || session.replace_start_col_byte == 0
    {
        return None;
    }

    let slash_col_byte = session.replace_start_col_byte.saturating_sub(1);
    if !line[slash_col_byte..session.replace_start_col_byte].starts_with('/') {
        return None;
    }

    let mut line = line.to_string();
    line.replace_range(slash_col_byte..session.replace_start_col_byte, " ");

    Some(AcceptedTagCompletion {
        line,
        cursor_col_byte: session.replace_start_col_byte,
    })
}

pub fn applied_cursor_col_byte(
    session: &TagCompletionSession,
    suggestion: &TagCompletionSuggestion,
) -> usize {
    session
        .replace_start_col_byte
        .saturating_add(suggestion.label.len())
}

fn find_token_start_col_byte(line: &str, cursor_col_byte: usize) -> Option<usize> {
    let prefix = &line[..cursor_col_byte];
    let start = prefix
        .char_indices()
        .rev()
        .find(|(_, ch)| ch.is_whitespace())
        .map(|(idx, ch)| idx.saturating_add(ch.len_utf8()))
        .unwrap_or(0);
    let token = &line[start..cursor_col_byte];
    token.starts_with('#').then_some(start)
}

fn find_token_end_col_byte(line: &str, cursor_col_byte: usize) -> usize {
    let suffix = &line[cursor_col_byte..];
    suffix
        .char_indices()
        .find(|(_, ch)| ch.is_whitespace())
        .map(|(idx, _)| cursor_col_byte.saturating_add(idx))
        .unwrap_or(line.len())
}

fn split_parent_and_prefix(
    body_before_cursor: &str,
    body_start_col_byte: usize,
) -> Option<(String, String, usize)> {
    if body_before_cursor.is_empty() {
        return Some((String::new(), String::new(), body_start_col_byte));
    }

    let (parent_tag, current_prefix) = match body_before_cursor.rsplit_once('/') {
        Some((parent, prefix)) => (parent.to_string(), prefix.to_string()),
        None => (String::new(), body_before_cursor.to_string()),
    };

    if !parent_tag.is_empty() && parent_tag.split('/').any(|segment| segment.is_empty()) {
        return None;
    }

    let replace_start_col_byte = body_start_col_byte.saturating_add(
        body_before_cursor
            .len()
            .saturating_sub(current_prefix.len()),
    );

    Some((parent_tag, current_prefix, replace_start_col_byte))
}

fn find_node<'a>(node: &'a TreeMeta, path: &str) -> Option<&'a TreeMeta> {
    if path.is_empty() {
        return Some(node);
    }

    let mut current = node;
    for segment in path.split('/') {
        if segment.is_empty() {
            return None;
        }
        current = current
            .children
            .iter()
            .find(|child| child.label == segment)?;
    }
    Some(current)
}

#[cfg(test)]
mod tests {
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
        let session =
            session_for_cursor(&sample_meta(), &[line.to_string()], (0, line.len())).unwrap();

        let accepted = accept_suggestion(line, &session, &session.suggestions[0]);

        assert_eq!(accepted.line, "#docs/");
        assert_eq!(accepted.cursor_col_byte, "#docs/".len());
    }

    #[test]
    fn accept_suggestion_reuses_existing_child_separator() {
        let line = "#docs/seri/leaf";
        let session =
            session_for_cursor(&sample_meta(), &[line.to_string()], (0, "#docs/seri".len()))
                .unwrap();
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
        let session =
            session_for_cursor(&sample_meta(), &[line.to_string()], (0, line.len())).unwrap();

        let accepted = accept_space_after_trailing_slash(line, &session).unwrap();

        assert_eq!(accepted.line, "#docs ");
        assert_eq!(accepted.cursor_col_byte, "#docs ".len());
    }

    #[test]
    fn accept_space_after_trailing_slash_ignores_non_trailing_prefix_input() {
        let line = "#docs/se";
        let session =
            session_for_cursor(&sample_meta(), &[line.to_string()], (0, line.len())).unwrap();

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
}
