use super::{AcceptedTagCompletion, TagCompletionSession, TagCompletionSuggestion};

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
