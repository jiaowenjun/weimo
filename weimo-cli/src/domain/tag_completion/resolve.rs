use crate::model::TreeMeta;

use super::{TagCompletionSession, TagCompletionSuggestion};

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
