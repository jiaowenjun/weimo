pub(crate) fn is_valid_tag_boundary(text: &str, hash_byte_index: usize) -> bool {
    if hash_byte_index == 0 {
        return true;
    }
    let prev = text[..hash_byte_index].chars().last().unwrap_or(' ');
    prev.is_whitespace()
        || matches!(
            prev,
            '(' | '[' | '{' | '<' | '"' | '\'' | '“' | '‘' | '《'
        )
}

pub(crate) fn is_tag_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}
