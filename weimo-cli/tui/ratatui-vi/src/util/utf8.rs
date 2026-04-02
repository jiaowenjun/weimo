pub(crate) fn clamp_to_char_boundary(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

pub(crate) fn prev_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = clamp_to_char_boundary(s, idx);
    if i == 0 {
        return 0;
    }
    i -= 1;
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

pub(crate) fn next_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = clamp_to_char_boundary(s, idx);
    if i >= s.len() {
        return s.len();
    }
    i += 1;
    while i < s.len() && !s.is_char_boundary(i) {
        i += 1;
    }
    i.min(s.len())
}

pub(crate) fn byte_index_at_char(s: &str, desired_char: usize) -> usize {
    if desired_char == 0 {
        return 0;
    }
    match s.char_indices().nth(desired_char) {
        Some((idx, _)) => idx,
        None => s.len(),
    }
}

pub(crate) fn char_at(s: &str, col_byte: usize) -> Option<char> {
    if col_byte >= s.len() {
        return None;
    }
    let end = next_char_boundary(s, col_byte);
    s[col_byte..end].chars().next()
}
