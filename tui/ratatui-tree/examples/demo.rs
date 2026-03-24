use std::collections::{HashMap, VecDeque};
use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui_tree::{TreeEvent, TreeNode, TreeState, TreeWidget};

type DynResult<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> DynResult<()> {
    let mut terminal = init_terminal()?;
    let mut restore = RestoreTerminal::new();

    let mut app = App::new();
    while !app.should_quit {
        terminal.draw(|f| app.draw(f, f.area()))?;

        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    app.handle_key(key);
                }
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
    }

    restore.restore(&mut terminal)?;
    Ok(())
}

struct RestoreTerminal {
    restored: bool,
}

impl RestoreTerminal {
    fn new() -> Self {
        Self { restored: false }
    }

    fn restore(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> DynResult<()> {
        if self.restored {
            return Ok(());
        }
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;
        self.restored = true;
        Ok(())
    }
}

impl Drop for RestoreTerminal {
    fn drop(&mut self) {
        if self.restored {
            return;
        }
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen);
    }
}

fn init_terminal() -> DynResult<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;
    Ok(terminal)
}

struct App {
    tree_state: TreeState<&'static str, ()>,
    events: VecDeque<String>,
    activated_count: HashMap<&'static str, u32>,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        let tree = build_tree();
        let mut tree_state = TreeState::new(tree);
        tree_state.expand(&"root");
        Self {
            tree_state,
            events: VecDeque::new(),
            activated_count: HashMap::new(),
            should_quit: false,
        }
    }

    fn push_event(&mut self, msg: impl Into<String>) {
        const MAX: usize = 200;
        self.events.push_back(msg.into());
        while self.events.len() > MAX {
            self.events.pop_front();
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if self.tree_state.is_search_active() {
            if let Some(ev) = self.tree_state.handle_default_key(key) {
                self.handle_tree_event(ev);
            }
            return;
        }

        let tree_event = match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => {
                self.should_quit = true;
                return;
            }
            _ => self.tree_state.handle_default_key(key),
        };

        if let Some(ev) = tree_event {
            self.handle_tree_event(ev);
        }
    }

    fn handle_tree_event(&mut self, ev: TreeEvent<&'static str>) {
        match ev {
            TreeEvent::SelectionChanged { id } => {
                self.push_event(format!("SelectionChanged: {}", id));
            }
            TreeEvent::ExpandedChanged { id, expanded } => {
                self.push_event(format!(
                    "ExpandedChanged: {} => {}",
                    id,
                    if expanded { "expanded" } else { "collapsed" }
                ));
            }
            TreeEvent::Activated { id } => {
                let n = {
                    let entry = self.activated_count.entry(id).or_insert(0);
                    *entry += 1;
                    *entry
                };
                self.push_event(format!("Activated: {} (count: {})", id, n));
            }
        }
    }

    fn draw(&mut self, f: &mut ratatui::Frame, area: Rect) {
        let outer = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(3)])
            .split(area);

        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
            .split(outer[0]);

        let tree_block = Block::default()
            .borders(Borders::ALL)
            .title("ratatui-tree demo");
        let tree_inner = tree_block.inner(body[0]);
        f.render_widget(tree_block, body[0]);

        f.render_stateful_widget(TreeWidget::default(), tree_inner, &mut self.tree_state);

        let details = self.details_text();
        let details = Paragraph::new(details)
            .block(Block::default().borders(Borders::ALL).title("Details"))
            .wrap(Wrap { trim: true });
        f.render_widget(details, body[1]);

        let help = Paragraph::new(self.help_text())
            .block(Block::default().borders(Borders::TOP))
            .wrap(Wrap { trim: true });
        f.render_widget(help, outer[1]);
    }

    fn details_text(&self) -> Text<'static> {
        let mut lines: Vec<Line<'static>> = Vec::new();

        match self.tree_state.selected_id() {
            Some(id) => {
                let label = self.tree_state.selected_label().unwrap_or("<unknown>");
                let depth = self.tree_state.selected_depth().unwrap_or(0);
                let has_children = self.tree_state.selected_has_children().unwrap_or(false);
                let expanded = if has_children {
                    self.tree_state.is_expanded(id)
                } else {
                    false
                };
                lines.push(Line::from(format!("selected id: {}", id)));
                lines.push(Line::from(format!("label: {}", label)));
                lines.push(Line::from(format!("depth: {}", depth)));
                lines.push(Line::from(format!("has_children: {}", has_children)));
                lines.push(Line::from(format!("expanded: {}", expanded)));
                lines.push(Line::from(format!(
                    "path: {}",
                    path_string(self.tree_state.get_path(id))
                )));
            }
            None => {
                lines.push(Line::from("selected id: <none>"));
            }
        }

        lines.push(Line::from(""));
        if self.tree_state.is_search_active() {
            lines.push(Line::from(format!(
                "search: {} ({} results)",
                self.tree_state.search_query(),
                self.tree_state.search_results_count()
            )));
            lines.push(Line::from(""));
        }

        lines.push(Line::from("events:"));
        for msg in self.events.iter().rev().take(12) {
            lines.push(Line::from(format!("- {}", msg)));
        }

        Text::from(lines)
    }

    fn help_text(&self) -> Text<'static> {
        let line = "Ctrl+F: search | Up/Down/Left/Right 或 hjkl | Space: toggle | Enter: activate/select | g: goto root | G: goto last | z: toggle all | q: quit";
        Text::from(Line::from(line))
    }
}

fn path_string(path: Vec<&'static str>) -> String {
    path.join(" / ")
}

fn build_tree() -> TreeNode<&'static str, ()> {
    TreeNode::new("root", "Root", ()).children(vec![
        TreeNode::new("apps", "apps", ()).children(vec![
            TreeNode::new("app.ratatui", "ratatui", ()).children(vec![
                TreeNode::new("app.ratatui.tree", "ratatui-tree", ()),
                TreeNode::new("app.ratatui.term", "terminal", ()),
            ]),
            TreeNode::new("app.git", "git", ()),
            TreeNode::new("app.ripgrep", "ripgrep", ()),
        ]),
        TreeNode::new("config", "config", ()).children(vec![
            TreeNode::new("config.editor", "editor", ()).children(vec![
                TreeNode::new("config.editor.theme", "theme", ()),
                TreeNode::new("config.editor.font", "font", ()),
            ]),
            TreeNode::new("config.env", "env", ()),
        ]),
        TreeNode::new("data", "data", ()).children(vec![
            TreeNode::new("data.images", "images", ()),
            TreeNode::new("data.docs", "docs", ()),
            TreeNode::new("data.audio", "audio", ()),
        ]),
    ])
}
