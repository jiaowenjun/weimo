use super::Inline;

pub(crate) fn split_text_into_inlines_with_tags(text: &str) -> Vec<Inline> {
    if text.is_empty() {
        return Vec::new();
    }

    let mut out: Vec<Inline> = Vec::new();
    let mut scan = 0usize;
    let mut last_text_start = 0usize;

    while scan < text.len() {
        let Some(rel_hash) = text[scan..].find('#') else {
            break;
        };

        let hash = scan + rel_hash;
        if !crate::tui::ratatui_md::core::tag::is_valid_tag_boundary(text, hash) {
            scan = hash + 1;
            continue;
        }

        let Some((end, path)) = parse_tag_at(text, hash) else {
            scan = hash + 1;
            continue;
        };

        push_non_empty_text(&mut out, &text[last_text_start..hash]);
        out.push(Inline::Tag {
            raw: text[hash..end].to_owned(),
            path,
        });
        scan = end;
        last_text_start = end;
    }

    push_non_empty_text(&mut out, &text[last_text_start..]);
    out
}

fn push_non_empty_text(out: &mut Vec<Inline>, text: &str) {
    if !text.is_empty() {
        out.push(Inline::Text(text.to_owned()));
    }
}

fn parse_tag_at(text: &str, hash_byte_index: usize) -> Option<(usize, Vec<String>)> {
    let mut i = hash_byte_index;
    if text.as_bytes().get(i) != Some(&b'#') {
        return None;
    }
    i += 1;
    if i >= text.len() {
        return None;
    }

    let mut segments: Vec<String> = Vec::new();
    let mut current = String::new();

    while i < text.len() {
        let c = text[i..].chars().next()?;
        match c {
            '/' => {
                if current.is_empty() {
                    return None;
                }
                segments.push(std::mem::take(&mut current));
                i += c.len_utf8();
            }
            c if crate::tui::ratatui_md::core::tag::is_tag_char(c) => {
                current.push(c);
                i += c.len_utf8();
            }
            _ => break,
        }
    }

    if current.is_empty() {
        return None;
    }
    segments.push(current);

    Some((i, segments))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::ratatui_md::core::ir::Block;
    use crate::tui::ratatui_md::style::sheet::DefaultStyleSheet;

    fn tag(raw: &str, path: &[&str]) -> Inline {
        Inline::Tag {
            raw: raw.to_owned(),
            path: path.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn splits_simple_tags() {
        assert_eq!(
            split_text_into_inlines_with_tags("#tag1/subtag1 #tag2"),
            vec![
                tag("#tag1/subtag1", &["tag1", "subtag1"]),
                Inline::Text(" ".into()),
                tag("#tag2", &["tag2"])
            ]
        );
    }

    #[test]
    fn requires_boundary_before_hash() {
        assert_eq!(
            split_text_into_inlines_with_tags("foo#bar #ok"),
            vec![Inline::Text("foo#bar ".into()), tag("#ok", &["ok"])]
        );
    }

    #[test]
    fn allows_wrapping_punctuation() {
        assert_eq!(
            split_text_into_inlines_with_tags("(#tag),"),
            vec![
                Inline::Text("(".into()),
                tag("#tag", &["tag"]),
                Inline::Text("),".into())
            ]
        );
    }

    #[test]
    fn does_not_accept_empty_segments_or_trailing_slash() {
        assert_eq!(
            split_text_into_inlines_with_tags("#tag/ #tag//a"),
            vec![Inline::Text("#tag/ #tag//a".into())]
        );
    }

    #[test]
    fn builder_emits_inline_tag_tokens() {
        let markdown = "#tag1/subtag1 #tag2\n";
        let events = crate::tui::ratatui_md::core::parse::parse_events(
            markdown,
            crate::tui::ratatui_md::options::default_parse_options(),
        );
        let doc = crate::tui::ratatui_md::core::ir::build_document_from_events(
            &events,
            markdown,
            &DefaultStyleSheet,
        );

        assert_eq!(
            doc.blocks,
            vec![Block::Paragraph(vec![
                tag("#tag1/subtag1", &["tag1", "subtag1"]),
                Inline::Text(" ".into()),
                tag("#tag2", &["tag2"]),
            ])]
        );
    }
}
