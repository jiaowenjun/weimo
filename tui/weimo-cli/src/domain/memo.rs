use crate::model::MemoCreate;

pub fn memo_date(mt: &str) -> String {
    mt.split_whitespace()
        .next()
        .unwrap_or("")
        .chars()
        .take(10)
        .collect()
}

pub fn memo_preview(content: &str) -> String {
    let single_line = content
        .trim()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    single_line.chars().take(50).collect()
}

pub fn tags_line(tags: &[String]) -> String {
    if tags.is_empty() {
        return String::new();
    }

    tags.iter()
        .map(|tag| format!("#{}", tag))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn parse_content_with_tags(input: &str) -> MemoCreate {
    let mut lines: Vec<&str> = input.trim().split('\n').collect();
    let last = lines.last().copied().unwrap_or("");
    let mut tags = Vec::<String>::new();
    for part in last.split_whitespace() {
        let Some(rest) = part.strip_prefix('#') else {
            continue;
        };
        if !rest.is_empty() {
            tags.push(rest.to_string());
        }
    }

    let content = if tags.is_empty() {
        "".to_string()
    } else {
        lines.pop();
        lines.join("\n")
    };

    if tags.is_empty() {
        tags.push("无".to_string());
        MemoCreate {
            content: input.trim().to_string(),
            tags,
        }
    } else {
        MemoCreate {
            content: content.trim().to_string(),
            tags,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tags_from_last_line() {
        let out = parse_content_with_tags("hello\n\n#a #b");
        assert_eq!(out.content, "hello");
        assert_eq!(out.tags, vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn parse_default_tag() {
        let out = parse_content_with_tags("hello");
        assert_eq!(out.content, "hello");
        assert_eq!(out.tags, vec!["无".to_string()]);
    }

    #[test]
    fn parse_content_empty_when_input_is_only_tags() {
        let out = parse_content_with_tags("#a #b");
        assert_eq!(out.content, "");
        assert_eq!(out.tags, vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn parse_ignores_non_tag_tokens_on_last_line() {
        let out = parse_content_with_tags("hello\n\n#tag not_a_tag #x");
        assert_eq!(out.content, "hello");
        assert_eq!(out.tags, vec!["tag".to_string(), "x".to_string()]);
    }

    #[test]
    fn memo_date_takes_yyyy_mm_dd() {
        assert_eq!(memo_date("2026-01-20 12:34"), "2026-01-20".to_string());
    }

    #[test]
    fn memo_preview_is_single_line_and_truncated() {
        let input = "第一行\n\n第二行  还有  空格";
        let out = memo_preview(input);
        assert!(!out.contains('\n'));
        assert!(out.contains(' '));

        let long = "a".repeat(200);
        assert_eq!(memo_preview(&long).chars().count(), 50);
    }

    #[test]
    fn tags_line_uses_editor_style() {
        let out = tags_line(&["a".to_string(), "tag/name".to_string()]);
        assert_eq!(out, "#a #tag/name");
    }

    #[test]
    fn tags_line_is_empty_when_no_tags() {
        assert_eq!(tags_line(&[]), "");
    }
}
