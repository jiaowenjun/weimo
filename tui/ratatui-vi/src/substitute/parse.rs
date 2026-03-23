#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SubstituteRange {
    CurrentLine,
    WholeFile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SubstituteCommand {
    pub(crate) range: SubstituteRange,
    pub(crate) pattern: String,
    pub(crate) replace: String,
    pub(crate) global: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PartialSubstituteCommand {
    pub(crate) range: SubstituteRange,
    pub(crate) pattern: String,
    pub(crate) global: bool,
}

fn parse_substitute_prefix(raw: &str) -> Option<(SubstituteRange, &str)> {
    let mut rest = raw;
    let range = if let Some(stripped) = rest.strip_prefix('%') {
        rest = stripped;
        SubstituteRange::WholeFile
    } else {
        SubstituteRange::CurrentLine
    };
    if !rest.starts_with('s') {
        return None;
    }
    rest = &rest[1..];
    Some((range, rest))
}

pub(crate) fn parse_substitute_command_partial(raw: &str) -> Option<PartialSubstituteCommand> {
    let (range, mut rest) = parse_substitute_prefix(raw)?;
    if rest.is_empty() {
        return Some(PartialSubstituteCommand {
            range,
            pattern: String::new(),
            global: false,
        });
    }
    let delim = rest.chars().next().unwrap();
    rest = &rest[delim.len_utf8()..];
    let (pattern, rest) = parse_substitute_segment(rest, delim, true).ok()?;
    let mut global = false;
    if !rest.is_empty() {
        let (_, rest) = parse_substitute_segment(rest, delim, true).ok()?;
        if !rest.is_empty() {
            global = rest.contains('g');
        }
    }
    Some(PartialSubstituteCommand {
        range,
        pattern,
        global,
    })
}

pub(crate) fn parse_substitute_command(raw: &str) -> Option<Result<SubstituteCommand, String>> {
    let (range, mut rest) = parse_substitute_prefix(raw)?;
    if rest.is_empty() {
        return Some(Err("替换命令错误: 缺少分隔符".to_string()));
    }
    let delim = rest.chars().next().unwrap();
    rest = &rest[delim.len_utf8()..];
    let (pattern, rest) = match parse_substitute_segment(rest, delim, false) {
        Ok(result) => result,
        Err(err) => return Some(Err(format!("替换命令错误: {}", err))),
    };
    let (replace, rest) = match parse_substitute_segment(rest, delim, true) {
        Ok(result) => result,
        Err(err) => return Some(Err(format!("替换命令错误: {}", err))),
    };
    if !rest.is_empty() && rest.chars().any(|c| c != 'g') {
        return Some(Err("替换命令错误: 不支持的标志".to_string()));
    }
    let global = rest.contains('g');
    Some(Ok(SubstituteCommand {
        range,
        pattern,
        replace,
        global,
    }))
}

fn parse_substitute_segment(
    input: &str,
    delim: char,
    allow_eof: bool,
) -> Result<(String, &str), String> {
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
            if next == delim || next == '\\' {
                out.push(next);
            } else {
                out.push('\\');
                out.push(next);
            }
            idx = next_start + next_len;
            continue;
        }
        if c == delim {
            let rest = &input[idx + c_len..];
            return Ok((out, rest));
        }
        out.push(c);
        idx += c_len;
    }
    if allow_eof {
        Ok((out, ""))
    } else {
        Err("未闭合分隔符".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_substitute_parses_range_and_pattern() {
        let spec = parse_substitute_command_partial("%s/foo").unwrap();
        assert_eq!(spec.range, SubstituteRange::WholeFile);
        assert_eq!(spec.pattern, "foo");
        assert!(!spec.global);

        let spec = parse_substitute_command_partial("s/foo").unwrap();
        assert_eq!(spec.range, SubstituteRange::CurrentLine);
        assert_eq!(spec.pattern, "foo");
        assert!(!spec.global);
    }

    #[test]
    fn partial_substitute_detects_global_only_after_third_delim() {
        let spec = parse_substitute_command_partial("s/foo/bar").unwrap();
        assert_eq!(spec.pattern, "foo");
        assert!(!spec.global);

        let spec = parse_substitute_command_partial("s/foo/bar/g").unwrap();
        assert_eq!(spec.pattern, "foo");
        assert!(spec.global);
    }

    #[test]
    fn partial_substitute_unescapes_delimiter() {
        let spec = parse_substitute_command_partial("s/fo\\//").unwrap();
        assert_eq!(spec.pattern, "fo/");
    }

    #[test]
    fn partial_substitute_rejects_non_substitute() {
        assert!(parse_substitute_command_partial("wq").is_none());
        assert!(parse_substitute_command_partial("%wq").is_none());
    }
}

