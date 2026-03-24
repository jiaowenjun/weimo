use std::collections::HashSet;
use std::hash::Hash;
use std::marker::PhantomData;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{List, ListItem, ListState, Paragraph, StatefulWidget, Widget};

use crate::model::{TreeIndex, TreeNode, TreeRow, flatten_visible};
use crate::search::{SearchEntry, SearchMatch, build_index as build_search_index, search};

const DEFAULT_SYMBOLS: TreeSymbols = TreeSymbols {
    expanded: "▾",
    collapsed: "▸",
    leaf: "•",
    indent: "  ",
};

#[derive(Debug, Clone, Copy)]
struct TreeSymbols {
    expanded: &'static str,
    collapsed: &'static str,
    leaf: &'static str,
    indent: &'static str,
}

fn default_highlight_style() -> Style {
    Style::default()
        .add_modifier(Modifier::BOLD)
        .bg(Color::Blue)
}

fn dim_style() -> Style {
    Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::DIM)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeEvent<Id> {
    SelectionChanged { id: Id },
    Activated { id: Id },
    ExpandedChanged { id: Id, expanded: bool },
}

#[derive(Debug, Clone)]
struct TreeSearchState<Id> {
    active: bool,
    query: String,
    selected: usize,
    matches: Vec<SearchMatch<Id>>,
}

impl<Id> Default for TreeSearchState<Id> {
    fn default() -> Self {
        Self {
            active: false,
            query: String::new(),
            selected: 0,
            matches: Vec::new(),
        }
    }
}

impl<Id> TreeSearchState<Id> {
    fn open(&mut self) {
        self.active = true;
        self.query.clear();
        self.selected = 0;
        self.matches.clear();
    }

    fn close(&mut self) {
        self.active = false;
        self.query.clear();
        self.selected = 0;
        self.matches.clear();
    }

    fn selected_index(&self) -> Option<usize> {
        if self.matches.is_empty() {
            None
        } else {
            Some(self.selected.min(self.matches.len().saturating_sub(1)))
        }
    }

    fn selected_match(&self) -> Option<&SearchMatch<Id>> {
        self.selected_index()
            .and_then(|index| self.matches.get(index))
    }

    fn move_up(&mut self) {
        let max = self.matches.len().saturating_sub(1);
        self.selected = if self.selected == 0 {
            max
        } else {
            self.selected - 1
        };
    }

    fn move_down(&mut self) {
        let max = self.matches.len().saturating_sub(1);
        self.selected = if self.selected >= max {
            0
        } else {
            self.selected + 1
        };
    }
}

#[derive(Debug, Clone)]
pub struct TreeState<Id, T> {
    tree: Option<TreeNode<Id, T>>,
    list_state: ListState,
    expanded: HashSet<Id>,
    selected_id: Option<Id>,
    all_expanded: bool,
    rows: Vec<TreeRow<Id>>,
    index: TreeIndex<Id>,
    search_index: Vec<SearchEntry<Id>>,
    search: TreeSearchState<Id>,
}

impl<Id: Eq + Hash + Clone, T> Default for TreeState<Id, T> {
    fn default() -> Self {
        Self {
            tree: None,
            list_state: ListState::default(),
            expanded: HashSet::new(),
            selected_id: None,
            all_expanded: false,
            rows: Vec::new(),
            index: TreeIndex::default(),
            search_index: Vec::new(),
            search: TreeSearchState::default(),
        }
    }
}

impl<Id: Eq + Hash + Clone, T> TreeState<Id, T> {
    pub fn new(tree: TreeNode<Id, T>) -> Self {
        let mut state = Self::default();
        state.set_tree(Some(tree));
        state
    }

    pub fn set_tree(&mut self, tree: Option<TreeNode<Id, T>>) {
        let keep_selected = self.selected_id.clone();
        let selected_index = self.list_state.selected();
        let (rows, index) = Self::rebuild_visible(tree.as_ref(), &self.expanded);
        let search_index = build_search_index(tree.as_ref());
        self.tree = tree;
        self.rows = rows;
        self.index = index;
        self.search_index = search_index;
        self.sync_selection(keep_selected, selected_index);
        self.sync_all_expanded();
        self.refresh_search();
    }

    pub fn refresh(&mut self) {
        let keep_selected = self.selected_id.clone();
        let selected_index = self.list_state.selected();
        let (rows, index) = Self::rebuild_visible(self.tree.as_ref(), &self.expanded);
        let search_index = build_search_index(self.tree.as_ref());
        self.rows = rows;
        self.index = index;
        self.search_index = search_index;
        self.sync_selection(keep_selected, selected_index);
        self.sync_all_expanded();
        self.refresh_search();
    }

    pub fn rows_count(&self) -> usize {
        self.rows.len()
    }

    pub fn for_each_row<F>(&self, mut f: F)
    where
        F: FnMut(Id, &str, usize, bool),
    {
        for row in &self.rows {
            f(row.id.clone(), &row.label, row.depth, row.has_children);
        }
    }

    pub fn find_row_by_id(&self, id: &Id) -> Option<(String, usize, bool)> {
        self.rows
            .iter()
            .find(|r| &r.id == id)
            .map(|r| (r.label.clone(), r.depth, r.has_children))
    }

    pub fn is_expanded(&self, id: &Id) -> bool {
        self.expanded.contains(id)
    }

    pub fn expand(&mut self, id: &Id) -> bool {
        if !self.index.has_children(id) {
            return false;
        }
        if self.expanded.insert(id.clone()) {
            self.refresh();
            true
        } else {
            false
        }
    }

    pub fn collapse(&mut self, id: &Id) -> bool {
        if self.expanded.remove(id) {
            self.refresh();
            true
        } else {
            false
        }
    }

    pub fn toggle_expand(&mut self, id: &Id) {
        if self.expanded.contains(id) {
            self.collapse(id);
        } else {
            self.expand(id);
        }
    }

    pub fn expand_all(&mut self) {
        for (id, children) in &self.index.children {
            if !children.is_empty() {
                self.expanded.insert(id.clone());
            }
        }
        self.refresh();
    }

    pub fn collapse_all(&mut self) {
        self.expanded.clear();
        self.refresh();
    }

    pub fn select_id(&mut self, id: &Id) -> bool {
        let Some(i) = self.rows.iter().position(|r| &r.id == id) else {
            return false;
        };
        self.list_state.select(Some(i));
        self.selected_id = Some(self.rows[i].id.clone());
        true
    }

    pub fn selected_id(&self) -> Option<&Id> {
        self.list_state
            .selected()
            .and_then(|i| self.rows.get(i))
            .map(|r| &r.id)
    }

    pub fn selected_label(&self) -> Option<&str> {
        self.list_state
            .selected()
            .and_then(|i| self.rows.get(i))
            .map(|r| r.label.as_str())
    }

    pub fn selected_depth(&self) -> Option<usize> {
        self.list_state
            .selected()
            .and_then(|i| self.rows.get(i))
            .map(|r| r.depth)
    }

    pub fn selected_has_children(&self) -> Option<bool> {
        self.list_state
            .selected()
            .and_then(|i| self.rows.get(i))
            .map(|r| r.has_children)
    }

    pub fn is_search_active(&self) -> bool {
        self.search.active
    }

    pub fn open_search(&mut self) {
        self.search.open();
        self.refresh_search();
    }

    pub fn cancel_search(&mut self) {
        self.search.close();
    }

    pub fn search_query(&self) -> &str {
        &self.search.query
    }

    pub fn search_results_count(&self) -> usize {
        self.search.matches.len()
    }

    pub fn get_path(&self, id: &Id) -> Vec<Id> {
        let mut parts: Vec<Id> = vec![id.clone()];
        let mut cur = id.clone();
        while let Some(parent) = self.index.parent_of(&cur) {
            parts.push(parent.clone());
            cur = parent;
        }
        parts.reverse();
        parts
    }

    pub fn move_up(&mut self) -> Option<TreeEvent<Id>> {
        if self.rows.is_empty() {
            return None;
        }
        let next = match self.list_state.selected() {
            Some(i) if i > 0 => i - 1,
            Some(_) => 0,
            None => 0,
        };
        self.list_state.select(Some(next));
        self.sync_selected_id()
            .map(|id| TreeEvent::SelectionChanged { id })
    }

    pub fn move_down(&mut self) -> Option<TreeEvent<Id>> {
        if self.rows.is_empty() {
            return None;
        }
        let len = self.rows.len();
        let next = match self.list_state.selected() {
            Some(i) if i + 1 < len => i + 1,
            Some(i) => i,
            None => 0,
        };
        self.list_state.select(Some(next));
        self.sync_selected_id()
            .map(|id| TreeEvent::SelectionChanged { id })
    }

    pub fn left(&mut self) -> Option<TreeEvent<Id>> {
        let id = self.selected_id().cloned()?;

        if self.index.has_children(&id) && self.expanded.contains(&id) {
            self.expanded.remove(&id);
            self.refresh();
            return Some(TreeEvent::ExpandedChanged {
                id,
                expanded: false,
            });
        }

        let parent = self.index.parent_of(&id)?;
        if self.select_id(&parent) {
            return Some(TreeEvent::SelectionChanged { id: parent });
        }
        None
    }

    pub fn right(&mut self) -> Option<TreeEvent<Id>> {
        let id = self.selected_id().cloned()?;

        if self.index.has_children(&id) && !self.expanded.contains(&id) {
            self.expanded.insert(id.clone());
            self.refresh();
            return Some(TreeEvent::ExpandedChanged { id, expanded: true });
        }

        let child = self.index.first_child_of(&id)?;
        if self.select_id(&child) {
            return Some(TreeEvent::SelectionChanged { id: child });
        }
        None
    }

    pub fn toggle_expand_selected(&mut self) -> Option<TreeEvent<Id>> {
        let id = self.selected_id().cloned()?;
        if !self.index.has_children(&id) {
            return None;
        }
        if self.expanded.contains(&id) {
            self.expanded.remove(&id);
            self.refresh();
            Some(TreeEvent::ExpandedChanged {
                id,
                expanded: false,
            })
        } else {
            self.expanded.insert(id.clone());
            self.refresh();
            Some(TreeEvent::ExpandedChanged { id, expanded: true })
        }
    }

    pub fn activate(&mut self) -> Option<TreeEvent<Id>> {
        let id = self.selected_id().cloned()?;
        Some(TreeEvent::Activated { id })
    }

    pub fn prev_sibling(&mut self) -> Option<TreeEvent<Id>> {
        let id = self.selected_id().cloned()?;
        let sibling = self.index.prev_sibling_of(&id)?;
        if self.select_id(&sibling) {
            return Some(TreeEvent::SelectionChanged { id: sibling });
        }
        None
    }

    pub fn next_sibling(&mut self) -> Option<TreeEvent<Id>> {
        let id = self.selected_id().cloned()?;
        let sibling = self.index.next_sibling_of(&id)?;
        if self.select_id(&sibling) {
            return Some(TreeEvent::SelectionChanged { id: sibling });
        }
        None
    }

    pub fn goto_root(&mut self) -> Option<TreeEvent<Id>> {
        if self.rows.is_empty() {
            return None;
        }
        let root_id = self.rows.first().map(|r| r.id.clone());
        if let Some(id) = root_id
            && self.select_id(&id)
        {
            return Some(TreeEvent::SelectionChanged { id });
        }
        None
    }

    pub fn goto_last(&mut self) -> Option<TreeEvent<Id>> {
        if self.rows.is_empty() {
            return None;
        }
        let last_id = self.rows.last().map(|r| r.id.clone());
        if let Some(id) = last_id
            && self.select_id(&id)
        {
            return Some(TreeEvent::SelectionChanged { id });
        }
        None
    }

    pub fn toggle_all_expand(&mut self) -> Option<TreeEvent<Id>> {
        self.all_expanded = !self.all_expanded;
        self.expanded.clear();
        if self.all_expanded {
            for (id, children) in &self.index.children {
                if !children.is_empty() {
                    self.expanded.insert(id.clone());
                }
            }
        } else if let Some(root_id) = self.rows.first().map(|r| &r.id) {
            self.expanded.insert(root_id.clone());
        }
        self.refresh();
        None
    }

    pub fn search_backspace(&mut self) {
        self.search.query.pop();
        self.refresh_search();
    }

    pub fn search_input_char(&mut self, ch: char) {
        self.search.query.push(ch);
        self.refresh_search();
    }

    pub fn search_move_up(&mut self) {
        self.search.move_up();
    }

    pub fn search_move_down(&mut self) {
        self.search.move_down();
    }

    pub fn accept_search(&mut self) -> Option<TreeEvent<Id>> {
        let matched = self.search.selected_match()?.clone();
        let id = matched.id;
        self.search.close();
        self.expand_to_id(&id);
        if self.select_id(&id) {
            Some(TreeEvent::Activated { id })
        } else {
            None
        }
    }

    pub fn handle_default_key(&mut self, key: KeyEvent) -> Option<TreeEvent<Id>> {
        if key.code == KeyCode::Char('f') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.open_search();
            return None;
        }

        if self.search.active {
            return match key.code {
                KeyCode::Esc => {
                    self.cancel_search();
                    None
                }
                KeyCode::Enter => self.accept_search(),
                KeyCode::Up | KeyCode::BackTab => {
                    self.search_move_up();
                    None
                }
                KeyCode::Down | KeyCode::Tab => {
                    self.search_move_down();
                    None
                }
                KeyCode::Backspace => {
                    self.search_backspace();
                    None
                }
                KeyCode::Char(ch) if is_search_printable(key.modifiers) => {
                    self.search_input_char(ch);
                    None
                }
                _ => None,
            };
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_up(),
            KeyCode::Down | KeyCode::Char('j') => self.move_down(),
            KeyCode::Char('K') => self.prev_sibling(),
            KeyCode::Char('J') => self.next_sibling(),
            KeyCode::Left | KeyCode::Char('h') => self.left(),
            KeyCode::Right | KeyCode::Char('l') => self.right(),
            KeyCode::Char(' ') => self.toggle_expand_selected(),
            KeyCode::Enter => self.activate(),
            KeyCode::Char('g') => self.goto_root(),
            KeyCode::Char('G') => self.goto_last(),
            KeyCode::Char('z') => self.toggle_all_expand(),
            _ => None,
        }
    }

    fn rebuild_visible(
        root: Option<&TreeNode<Id, T>>,
        expanded: &HashSet<Id>,
    ) -> (Vec<TreeRow<Id>>, TreeIndex<Id>) {
        let Some(r) = root else {
            return (Vec::new(), TreeIndex::default());
        };

        let index = TreeIndex::build(r);
        let rows = flatten_visible(Some(r), expanded);
        (rows, index)
    }

    fn refresh_search(&mut self) {
        if !self.search.active {
            return;
        }

        self.search.matches = search(&self.search_index, &self.search.query);
        self.search.selected = self
            .search
            .selected
            .min(self.search.matches.len().saturating_sub(1));
    }

    fn expand_to_id(&mut self, id: &Id) {
        let mut current = self.index.parent_of(id);
        while let Some(parent) = current {
            self.expanded.insert(parent.clone());
            current = self.index.parent_of(&parent);
        }
        self.refresh();
    }

    fn sync_selection(&mut self, keep_selected: Option<Id>, previous_index: Option<usize>) {
        if self.rows.is_empty() {
            self.list_state.select(None);
            self.selected_id = None;
            return;
        }

        if let Some(id) = keep_selected
            && self.select_visible_or_ancestor(&id)
        {
            return;
        }

        let next = previous_index
            .unwrap_or(0)
            .min(self.rows.len().saturating_sub(1));
        self.list_state.select(Some(next));
        self.selected_id = Some(self.rows[next].id.clone());
    }

    fn select_visible_or_ancestor(&mut self, id: &Id) -> bool {
        let mut current = Some(id.clone());
        while let Some(candidate) = current {
            if let Some(i) = self.rows.iter().position(|r| r.id == candidate) {
                self.list_state.select(Some(i));
                self.selected_id = Some(self.rows[i].id.clone());
                return true;
            }
            current = self.index.parent_of(&candidate);
        }
        false
    }

    fn sync_selected_id(&mut self) -> Option<Id> {
        let i = self.list_state.selected()?;
        let row = self.rows.get(i)?;
        self.selected_id = Some(row.id.clone());
        Some(row.id.clone())
    }

    fn sync_all_expanded(&mut self) {
        let expandable_nodes = self
            .index
            .children
            .iter()
            .filter(|(_, children)| !children.is_empty());
        let mut saw_expandable = false;
        self.all_expanded = expandable_nodes.fold(true, |all_expanded, (id, _)| {
            saw_expandable = true;
            all_expanded && self.expanded.contains(id)
        });
        if !saw_expandable {
            self.all_expanded = false;
        }
    }
}

fn is_search_printable(modifiers: KeyModifiers) -> bool {
    !modifiers.contains(KeyModifiers::CONTROL)
        && !modifiers.contains(KeyModifiers::ALT)
        && !modifiers.contains(KeyModifiers::META)
}

#[derive(Debug, Clone, Copy)]
pub struct TreeWidget<Id, T> {
    highlight_style: Style,
    marker: PhantomData<(Id, T)>,
}

impl<Id, T> TreeWidget<Id, T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn highlight_style(mut self, style: Style) -> Self {
        self.highlight_style = style;
        self
    }
}

impl<Id, T> Default for TreeWidget<Id, T> {
    fn default() -> Self {
        Self {
            highlight_style: default_highlight_style(),
            marker: PhantomData,
        }
    }
}

impl<Id: Eq + Hash + Clone, T> StatefulWidget for TreeWidget<Id, T> {
    type State = TreeState<Id, T>;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if state.search.active {
            render_search(area, buf, state, self.highlight_style);
            return;
        }

        let items: Vec<ListItem> = state
            .rows
            .iter()
            .map(|r| {
                let indent = DEFAULT_SYMBOLS.indent.repeat(r.depth);
                let marker = if r.has_children {
                    if state.is_expanded(&r.id) {
                        DEFAULT_SYMBOLS.expanded
                    } else {
                        DEFAULT_SYMBOLS.collapsed
                    }
                } else {
                    DEFAULT_SYMBOLS.leaf
                };
                let label = format!("{}{} {}", indent, marker, r.label);
                ListItem::new(label)
            })
            .collect();

        let list = List::new(items).highlight_style(self.highlight_style);
        StatefulWidget::render(list, area, buf, &mut state.list_state);
    }
}

fn render_search<Id, T>(
    area: Rect,
    buf: &mut Buffer,
    state: &TreeState<Id, T>,
    highlight_style: Style,
) {
    let chunks = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(0)])
        .split(area);

    let status = search_status_line(state);
    Paragraph::new(Text::from(vec![
        Line::from(vec![
            Span::styled("搜索: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(state.search.query.as_str()),
        ]),
        Line::from(Span::styled(status, dim_style())),
    ]))
    .render(chunks[0], buf);

    if state.search.query.trim().is_empty() {
        Paragraph::new(Text::from(vec![
            Line::from(Span::styled("输入名称、全拼或首字母开始搜索", dim_style())),
            Line::from(Span::styled("例如: 刷新 / shuaxin / sx", dim_style())),
        ]))
        .render(chunks[1], buf);
        return;
    }

    if state.search.matches.is_empty() {
        Paragraph::new(Text::from(vec![
            Line::from(Span::styled("没有匹配结果", dim_style())),
            Line::from(Span::styled("试试中文、全拼或首字母", dim_style())),
        ]))
        .render(chunks[1], buf);
        return;
    }

    let selected = state.search.selected_index().unwrap_or(0);
    let item_height = 2usize;
    let visible = (chunks[1].height as usize / item_height).max(1);
    let start = selected
        .saturating_sub(visible / 2)
        .min(state.search.matches.len().saturating_sub(visible));
    let end = (start + visible).min(state.search.matches.len());

    let path_style = Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::DIM);

    let mut lines = Vec::new();
    for (index, matched) in state
        .search
        .matches
        .iter()
        .enumerate()
        .take(end)
        .skip(start)
    {
        if index == selected {
            lines.push(Line::from(Span::styled(
                format!("> {}", matched.label),
                highlight_style,
            )));
            lines.push(Line::from(Span::styled(
                format!("  {}", matched.path),
                highlight_style,
            )));
        } else {
            lines.push(Line::from(Span::raw(format!("  {}", matched.label))));
            lines.push(Line::from(Span::styled(
                format!("  {}", matched.path),
                path_style,
            )));
        }
    }

    Paragraph::new(Text::from(lines)).render(chunks[1], buf);
}

fn search_status_line<Id, T>(state: &TreeState<Id, T>) -> String {
    if state.search.query.trim().is_empty() {
        return "输入后开始搜索 · Esc 取消".to_string();
    }

    if state.search.matches.is_empty() {
        return "0 个结果 · Backspace 删除 · Esc 取消".to_string();
    }

    let current = state
        .search
        .selected_index()
        .map(|index| index + 1)
        .unwrap_or(0);
    format!(
        "{current}/{} · Enter 选中 · Esc 取消 · ↑↓ 切换",
        state.search.matches.len()
    )
}
