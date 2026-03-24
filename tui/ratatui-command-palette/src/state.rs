use std::borrow::Cow;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use pinyin::ToPinyin;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub description: Option<Cow<'static, str>>,
    pub category: Option<Cow<'static, str>>,
    pub shortcut: Option<Cow<'static, str>>,
}

impl Command {
    pub const fn new_static(
        id: &'static str,
        name: &'static str,
        description: Option<&'static str>,
        category: Option<&'static str>,
        shortcut: Option<&'static str>,
    ) -> Self {
        Self {
            id: Cow::Borrowed(id),
            name: Cow::Borrowed(name),
            description: match description {
                Some(value) => Some(Cow::Borrowed(value)),
                None => None,
            },
            category: match category {
                Some(value) => Some(Cow::Borrowed(value)),
                None => None,
            },
            shortcut: match shortcut {
                Some(value) => Some(Cow::Borrowed(value)),
                None => None,
            },
        }
    }
}

pub struct PaletteState {
    pub query: String,
    pub selected: usize,
    cmds: Vec<Command>,
    filtered_indices: Vec<usize>,
    indexed_cmds: Vec<IndexedCommand>,
}

struct IndexedCommand {
    name_lower: String,
    name_pinyin: String,
    name_initials: String,
    desc_lower: String,
    desc_pinyin: String,
    desc_initials: String,
    cat_lower: String,
    cat_pinyin: String,
    cat_initials: String,
    shortcut_lower: String,
}

impl PaletteState {
    pub fn new(cmds: Vec<Command>) -> Self {
        let indexed_cmds = cmds.iter().map(build_indexed_cmd).collect::<Vec<_>>();
        let filtered_indices = (0..cmds.len()).collect();
        Self {
            query: String::new(),
            selected: 0,
            cmds,
            filtered_indices,
            indexed_cmds,
        }
    }

    pub fn handle_event(&mut self, event: &KeyEvent) -> Option<&str> {
        if event.kind != KeyEventKind::Press {
            return None;
        }

        match event.code {
            KeyCode::Esc => Some(""),
            KeyCode::Enter => self.selected_id(),
            KeyCode::Up | KeyCode::BackTab => {
                self.move_up();
                None
            }
            KeyCode::Down | KeyCode::Tab => {
                self.move_down();
                None
            }
            KeyCode::Backspace => {
                self.query.pop();
                self.refresh();
                None
            }
            KeyCode::Char(ch) if is_printable(event.modifiers) => {
                self.query.push(ch);
                self.refresh();
                None
            }
            _ => None,
        }
    }

    pub fn visible(&self) -> &[Command] {
        &self.cmds
    }

    pub fn filtered_indices(&self) -> &[usize] {
        &self.filtered_indices
    }

    pub fn selected_index(&self) -> usize {
        self.selected
            .min(self.filtered_indices.len().saturating_sub(1))
    }

    pub fn selected_id(&self) -> Option<&str> {
        self.filtered_indices
            .get(self.selected_index())
            .map(|&idx| self.cmds[idx].id.as_ref())
    }

    pub fn move_up(&mut self) {
        let max = self.filtered_indices.len().saturating_sub(1);
        self.selected = if self.selected == 0 {
            max
        } else {
            self.selected - 1
        };
    }

    pub fn move_down(&mut self) {
        let max = self.filtered_indices.len().saturating_sub(1);
        self.selected = if self.selected >= max {
            0
        } else {
            self.selected + 1
        };
    }

    pub fn backspace(&mut self) {
        self.query.pop();
        self.refresh();
    }

    pub fn input_char(&mut self, ch: char) {
        self.query.push(ch);
        self.refresh();
    }

    pub fn refresh(&mut self) {
        self.filtered_indices = search(&self.indexed_cmds, &self.query);
        self.selected = 0;
    }
}

fn is_printable(mods: KeyModifiers) -> bool {
    !mods.contains(KeyModifiers::CONTROL)
        && !mods.contains(KeyModifiers::ALT)
        && !mods.contains(KeyModifiers::META)
}

fn build_indexed_cmd(cmd: &Command) -> IndexedCommand {
    let (name_pinyin, name_initials) = pinyin_forms(cmd.name.as_ref());
    let (desc_pinyin, desc_initials) = cmd
        .description
        .as_deref()
        .map(pinyin_forms)
        .unwrap_or_default();
    let (cat_pinyin, cat_initials) = cmd
        .category
        .as_deref()
        .map(pinyin_forms)
        .unwrap_or_default();

    IndexedCommand {
        name_lower: cmd.name.to_lowercase(),
        name_pinyin,
        name_initials,
        desc_lower: cmd.description.as_deref().unwrap_or("").to_lowercase(),
        desc_pinyin,
        desc_initials,
        cat_lower: cmd.category.as_deref().unwrap_or("").to_lowercase(),
        cat_pinyin,
        cat_initials,
        shortcut_lower: cmd.shortcut.as_deref().unwrap_or("").to_lowercase(),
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

fn search(index: &[IndexedCommand], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return (0..index.len()).collect();
    }

    let (cat_filter, terms) = parse_query(&q);
    let want_pinyin = terms.iter().any(|t| needs_pinyin(&t.raw))
        || cat_filter.as_ref().is_some_and(|f| needs_pinyin(&f.raw));

    let mut scored: Vec<(i32, usize)> = Vec::new();
    for (idx, cmd) in index.iter().enumerate() {
        if let Some(ref cf) = cat_filter
            && !matches_category(cmd, cf, want_pinyin)
        {
            continue;
        }
        if let Some(score) = score_command(cmd, &terms, want_pinyin) {
            scored.push((score, idx));
        }
    }

    scored.sort_by_key(|(s, _)| *s);
    scored.into_iter().map(|(_, i)| i).collect()
}

fn parse_query(q: &str) -> (Option<SearchTerm>, Vec<SearchTerm>) {
    let mut cat_filter: Option<SearchTerm> = None;
    let mut terms: Vec<SearchTerm> = Vec::new();

    for tok in q.split_whitespace() {
        if let Some(rest) = tok.strip_prefix("cat:") {
            cat_filter = Some(SearchTerm::new(rest));
        } else if let Some(rest) = tok.strip_prefix("category:") {
            cat_filter = Some(SearchTerm::new(rest));
        } else if let Some(rest) = tok.strip_prefix('@') {
            cat_filter = Some(SearchTerm::new(rest));
        } else {
            terms.push(SearchTerm::new(tok));
        }
    }

    if terms.is_empty() && cat_filter.is_some() {
        terms.push(SearchTerm::new(""));
    }

    (cat_filter, terms)
}

fn needs_pinyin(term: &str) -> bool {
    term.is_ascii() && term.chars().any(|c| c.is_ascii_alphabetic())
}

fn matches_category(idx: &IndexedCommand, filter: &SearchTerm, want_pinyin: bool) -> bool {
    idx.cat_lower.contains(&filter.raw)
        || (want_pinyin
            && !filter.pinyin.is_empty()
            && (idx.cat_pinyin.contains(&filter.pinyin)
                || idx.cat_initials.contains(&filter.pinyin)))
}

fn score_command(idx: &IndexedCommand, terms: &[SearchTerm], want_pinyin: bool) -> Option<i32> {
    terms.iter().try_fold(0i32, |acc, term| {
        score_term(idx, term, want_pinyin).map(|s| acc + s)
    })
}

fn score_term(idx: &IndexedCommand, term: &SearchTerm, want_pinyin: bool) -> Option<i32> {
    if term.raw.is_empty() {
        return Some(0);
    }

    let mut best: Option<i32> = None;

    best = pick_min(best, score_field(&idx.name_lower, &term.raw, 0, true));
    if want_pinyin && !term.pinyin.is_empty() {
        best = pick_min(
            best,
            score_field(&idx.name_pinyin, &term.pinyin, 220, false),
        );
        best = pick_min(
            best,
            score_field(&idx.name_initials, &term.pinyin, 240, false),
        );
    }

    best = pick_min(best, score_field(&idx.desc_lower, &term.raw, 100, false));
    if want_pinyin && !term.pinyin.is_empty() {
        best = pick_min(
            best,
            score_field(&idx.desc_pinyin, &term.pinyin, 320, false),
        );
        best = pick_min(
            best,
            score_field(&idx.desc_initials, &term.pinyin, 340, false),
        );
    }

    best = pick_min(best, score_field(&idx.cat_lower, &term.raw, 50, false));
    if want_pinyin && !term.pinyin.is_empty() {
        best = pick_min(best, score_field(&idx.cat_pinyin, &term.pinyin, 280, false));
        best = pick_min(
            best,
            score_field(&idx.cat_initials, &term.pinyin, 300, false),
        );
    }

    best = pick_min(
        best,
        idx.shortcut_lower.find(&term.raw).map(|p| 150 + p as i32),
    );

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
        subseq_gap(term, field).map(|g| 200 + g as i32)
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
    let mut last: usize = 0;
    for ch in needle.chars() {
        let mut found = None;
        for (i, h) in it.by_ref() {
            if h == ch {
                found = Some(i);
                break;
            }
        }
        let i = found?;
        if first.is_none() {
            first = Some(i);
        }
        last = i;
    }
    Some(last - first?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(id: &'static str, name: &'static str) -> Command {
        Command::new_static(id, name, None, None, None)
    }

    #[test]
    fn test_empty_query_returns_all() {
        let commands = vec![cmd("a", "A"), cmd("b", "B")];
        let state = PaletteState::new(commands);
        assert_eq!(state.filtered_indices().len(), 2);
    }

    #[test]
    fn test_search_by_name() {
        let commands = vec![cmd("refresh", "刷新"), cmd("help", "帮助")];
        let mut state = PaletteState::new(commands);
        state.query = "刷新".to_string();
        state.refresh();
        assert_eq!(state.filtered_indices(), &[0]);
    }

    #[test]
    fn test_search_by_pinyin() {
        let commands = vec![cmd("refresh", "刷新"), cmd("help", "帮助")];
        let mut state = PaletteState::new(commands);
        state.query = "shua".to_string();
        state.refresh();
        assert_eq!(state.filtered_indices(), &[0]);
    }

    #[test]
    fn test_search_by_initials() {
        let commands = vec![cmd("refresh", "刷新"), cmd("help", "帮助")];
        let mut state = PaletteState::new(commands);
        state.query = "sx".to_string();
        state.refresh();
        assert_eq!(state.filtered_indices(), &[0]);
    }

    #[test]
    fn test_search_by_initials_with_separator() {
        let commands = vec![cmd("refresh", "刷新"), cmd("help", "帮助")];
        let mut state = PaletteState::new(commands);
        state.query = "s/x".to_string();
        state.refresh();
        assert_eq!(state.filtered_indices(), &[0]);
    }

    #[test]
    fn test_navigation_wraps() {
        let commands = vec![cmd("a", "A"), cmd("b", "B")];
        let mut state = PaletteState::new(commands);
        assert_eq!(state.selected_index(), 0);
        state.move_down();
        assert_eq!(state.selected_index(), 1);
        state.move_down();
        assert_eq!(state.selected_index(), 0);
        state.move_up();
        assert_eq!(state.selected_index(), 1);
    }

    #[test]
    fn test_select_returns_id() {
        let commands = vec![cmd("a", "A"), cmd("b", "B")];
        let state = PaletteState::new(commands);
        assert_eq!(state.selected_id(), Some("a"));
    }

    #[test]
    fn test_esc_returns_empty() {
        let commands = vec![cmd("a", "A")];
        let mut state = PaletteState::new(commands);
        let key = KeyEvent::from(KeyCode::Esc);
        assert_eq!(state.handle_event(&key), Some(""));
    }

    #[test]
    fn input_char_and_backspace_update_query() {
        let commands = vec![cmd("a", "A")];
        let mut state = PaletteState::new(commands);
        state.input_char('x');
        assert_eq!(state.query, "x");
        state.backspace();
        assert!(state.query.is_empty());
    }
}
