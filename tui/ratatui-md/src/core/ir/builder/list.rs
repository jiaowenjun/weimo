use super::Ctx;

pub(super) fn current_list_is_unordered(ctx_stack: &[Ctx]) -> bool {
    for ctx in ctx_stack.iter().rev() {
        if let Ctx::List { ordered, .. } = ctx {
            return !*ordered;
        }
    }
    false
}

pub(super) fn detect_unordered_list_marker(source: &str, event_start: usize) -> Option<char> {
    let bytes = source.as_bytes();
    let start = event_start.min(bytes.len());

    let mut line_start = start;
    while line_start > 0 {
        if bytes[line_start - 1] == b'\n' {
            break;
        }
        line_start -= 1;
    }

    let mut i = line_start;
    loop {
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t') {
            i += 1;
        }

        if i < bytes.len() && bytes[i] == b'>' {
            i += 1;
            if i < bytes.len() && bytes[i] == b' ' {
                i += 1;
            }
            continue;
        }

        break;
    }

    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t') {
        i += 1;
    }

    let marker = *bytes.get(i)?;
    if !matches!(marker, b'-' | b'*' | b'+') {
        return None;
    }
    let next = *bytes.get(i + 1)?;
    if !matches!(next, b' ' | b'\t') {
        return None;
    }

    Some(marker as char)
}

