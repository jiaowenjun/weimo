pub(crate) fn transform_substitute_replace(input: &str) -> String {
    let mut out = String::new();
    let mut idx = 0;
    while idx < input.len() {
        let c = input[idx..].chars().next().unwrap();
        let c_len = c.len_utf8();
        if c == '\\' {
            let next_start = idx + c_len;
            if next_start >= input.len() {
                out.push('\\');
                idx = next_start;
                continue;
            }
            let next = input[next_start..].chars().next().unwrap();
            let next_len = next.len_utf8();
            if next == '&' {
                out.push('&');
            } else if next.is_ascii_digit() && next != '0' {
                out.push('$');
                out.push(next);
            } else if next == '\\' {
                out.push('\\');
            } else {
                out.push('\\');
                out.push(next);
            }
            idx = next_start + next_len;
            continue;
        }
        if c == '&' {
            out.push_str("$0");
        } else {
            out.push(c);
        }
        idx += c_len;
    }
    out
}

