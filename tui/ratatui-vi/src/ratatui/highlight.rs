use std::borrow::Cow;

use regex::Regex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HighlightPattern<'a> {
    Literal(Cow<'a, str>),
    Regex(Cow<'a, str>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightScope {
    AllLines,
    SingleLine(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightPerLine {
    First,
    All,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightQuery<'a> {
    pub pattern: HighlightPattern<'a>,
    pub scope: HighlightScope,
    pub per_line: HighlightPerLine,
}

fn find_all_matches(line: &str, pat: &str) -> Vec<(usize, usize)> {
    if pat.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    while start <= line.len() {
        if let Some(rel) = line[start..].find(pat) {
            let m_start = start + rel;
            let m_end = m_start + pat.len();
            out.push((m_start, m_end));
            start = m_end;
        } else {
            break;
        }
    }
    out
}

pub fn find_highlight_matches(
    line: &str,
    query: &HighlightQuery<'_>,
    re: Option<&Regex>,
) -> Vec<(usize, usize)> {
    match &query.pattern {
        HighlightPattern::Literal(pat) => match query.per_line {
            HighlightPerLine::All => find_all_matches(line, pat.as_ref()),
            HighlightPerLine::First => match line.find(pat.as_ref()) {
                Some(start) => vec![(start, start + pat.as_ref().len())],
                None => Vec::new(),
            },
        },
        HighlightPattern::Regex(_) => {
            let Some(re) = re else {
                return Vec::new();
            };
            match query.per_line {
                HighlightPerLine::First => re
                    .find(line)
                    .filter(|m| m.start() < m.end())
                    .map(|m| vec![(m.start(), m.end())])
                    .unwrap_or_default(),
                HighlightPerLine::All => re
                    .find_iter(line)
                    .filter(|m| m.start() < m.end())
                    .map(|m| (m.start(), m.end()))
                    .collect(),
            }
        }
    }
}

