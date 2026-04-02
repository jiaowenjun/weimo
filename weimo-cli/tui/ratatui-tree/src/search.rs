use pinyin::ToPinyin;

use crate::tui::ratatui_tree::model::TreeNode;

#[derive(Debug, Clone)]
pub(crate) struct SearchEntry<Id> {
    pub(crate) order: usize,
    pub(crate) id: Id,
    pub(crate) label: String,
    pub(crate) path: String,
    label_lower: String,
    label_pinyin: String,
    label_initials: String,
    path_lower: String,
    path_pinyin: String,
    path_initials: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SearchMatch<Id> {
    pub(crate) id: Id,
    pub(crate) label: String,
    pub(crate) path: String,
}

pub(crate) fn build_index<Id: Clone, T>(root: Option<&TreeNode<Id, T>>) -> Vec<SearchEntry<Id>> {
    let Some(root) = root else {
        return Vec::new();
    };

    let mut out = Vec::new();
    let mut path_labels = Vec::new();
    build_index_walk(root, &mut path_labels, &mut out);
    out
}

pub(crate) fn search<Id: Clone>(index: &[SearchEntry<Id>], query: &str) -> Vec<SearchMatch<Id>> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }

    let terms = q
        .split_whitespace()
        .map(SearchTerm::new)
        .collect::<Vec<SearchTerm>>();
    let want_pinyin = terms.iter().any(|term| needs_pinyin(&term.raw));

    let mut scored: Vec<(i32, usize)> = Vec::new();
    for entry in index {
        if let Some(score) = score_entry(entry, &terms, want_pinyin) {
            scored.push((score, entry.order));
        }
    }

    scored.sort_by_key(|(score, order)| (*score, *order));
    scored
        .into_iter()
        .map(|(_, order)| {
            let entry = &index[order];
            SearchMatch {
                id: entry.id.clone(),
                label: entry.label.clone(),
                path: entry.path.clone(),
            }
        })
        .collect()
}

fn build_index_walk<Id: Clone, T>(
    node: &TreeNode<Id, T>,
    path_labels: &mut Vec<String>,
    out: &mut Vec<SearchEntry<Id>>,
) {
    path_labels.push(node.label.clone());
    let full_path = path_labels.join(" / ");
    let path = display_path(path_labels);
    let (label_pinyin, label_initials) = pinyin_forms(&node.label);
    let (path_pinyin, path_initials) = pinyin_forms(&full_path);
    out.push(SearchEntry {
        order: out.len(),
        id: node.id.clone(),
        label: node.label.clone(),
        path,
        label_lower: node.label.to_lowercase(),
        label_pinyin,
        label_initials,
        path_lower: full_path.to_lowercase(),
        path_pinyin,
        path_initials,
    });
    for child in &node.children {
        build_index_walk(child, path_labels, out);
    }
    path_labels.pop();
}

fn display_path(path_labels: &[String]) -> String {
    if path_labels.len() > 1 && path_labels.first().is_some_and(|label| label == "全部") {
        path_labels[1..].join(" / ")
    } else {
        path_labels.join(" / ")
    }
}

fn pinyin_forms(s: &str) -> (String, String) {
    let mut plain = String::new();
    let mut initials = String::new();

    for ch in s.chars() {
        if ch.is_ascii() {
            let lc = ch.to_ascii_lowercase();
            if lc.is_ascii_alphanumeric() {
                plain.push(lc);
                initials.push(lc);
            }
            continue;
        }

        if let Some(py) = ch.to_pinyin() {
            let p = py.plain();
            plain.push_str(p);
            if let Some(first) = p.chars().next() {
                initials.push(first);
            }
        }
    }

    (plain, initials)
}

fn needs_pinyin(term: &str) -> bool {
    term.is_ascii() && term.chars().any(|ch| ch.is_ascii_alphabetic())
}

fn score_entry<Id>(
    entry: &SearchEntry<Id>,
    terms: &[SearchTerm],
    want_pinyin: bool,
) -> Option<i32> {
    terms.iter().try_fold(0i32, |acc, term| {
        score_term(entry, term, want_pinyin).map(|score| acc + score)
    })
}

fn score_term<Id>(entry: &SearchEntry<Id>, term: &SearchTerm, want_pinyin: bool) -> Option<i32> {
    let mut best: Option<i32> = None;

    best = pick_min(best, score_field(&entry.label_lower, &term.raw, 0, true));
    best = pick_min(best, score_field(&entry.path_lower, &term.raw, 60, true));

    if want_pinyin && !term.pinyin.is_empty() {
        best = pick_min(
            best,
            score_field(&entry.label_pinyin, &term.pinyin, 220, false),
        );
        best = pick_min(
            best,
            score_field(&entry.label_initials, &term.pinyin, 240, false),
        );
        best = pick_min(
            best,
            score_field(&entry.path_pinyin, &term.pinyin, 280, false),
        );
        best = pick_min(
            best,
            score_field(&entry.path_initials, &term.pinyin, 300, false),
        );
    }

    best
}

#[derive(Debug, Clone)]
struct SearchTerm {
    raw: String,
    pinyin: String,
}

impl SearchTerm {
    fn new(raw: &str) -> Self {
        Self {
            raw: raw.to_string(),
            pinyin: normalize_pinyin_term(raw),
        }
    }
}

fn normalize_pinyin_term(term: &str) -> String {
    term.chars()
        .filter_map(|ch| {
            if ch.is_ascii_alphanumeric() {
                Some(ch.to_ascii_lowercase())
            } else {
                None
            }
        })
        .collect()
}

fn pick_min(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

fn score_field(field: &str, term: &str, base: i32, allow_subseq: bool) -> Option<i32> {
    if let Some(pos) = field.find(term) {
        Some(base + pos as i32)
    } else if allow_subseq {
        subseq_gap(term, field).map(|gap| base + 200 + gap as i32)
    } else {
        None
    }
}

fn subseq_gap(needle: &str, haystack: &str) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }

    let mut it = haystack.chars().enumerate();
    let mut first: Option<usize> = None;
    let mut last = 0usize;

    for ch in needle.chars() {
        let mut found = None;
        for (index, candidate) in it.by_ref() {
            if candidate == ch {
                found = Some(index);
                break;
            }
        }
        let index = found?;
        if first.is_none() {
            first = Some(index);
        }
        last = index;
    }

    Some(last - first?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_path_omits_redundant_all_root_prefix() {
        let path = display_path(&[
            "全部".to_string(),
            "文档".to_string(),
            "全文搜索".to_string(),
        ]);

        assert_eq!(path, "文档 / 全文搜索");
    }

    #[test]
    fn display_path_keeps_non_all_root_prefix() {
        let path = display_path(&["Root".to_string(), "Docs".to_string()]);

        assert_eq!(path, "Root / Docs");
    }

    #[test]
    fn normalize_pinyin_term_ignores_visual_separators() {
        assert_eq!(normalize_pinyin_term("j/w/j"), "jwj");
        assert_eq!(normalize_pinyin_term("ji-wen_ji"), "jiwenji");
    }
}
