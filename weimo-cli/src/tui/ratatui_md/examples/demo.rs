use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::layout::{Constraint, Direction, Layout, Margin, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui_crossterm::CrosstermBackend;

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

struct App {
    markdown: Arc<String>,
    formatted_markdown: Arc<String>,
    markdown_path: Option<PathBuf>,
    raw_source_lines: Vec<String>,
    formatted_source_lines: Vec<String>,
    scroll_source: u16,
    scroll_rendered: u16,
    show_source: bool,
    focus: Focus,
    source_highlight: bool,
    source_view: SourceView,
}

impl App {
    fn new(markdown: String, markdown_path: Option<PathBuf>) -> Self {
        let markdown = Arc::new(markdown);
        let formatted_markdown = Arc::new(ratatui_md::format(markdown.as_str()));
        let raw_source_lines: Vec<String> = markdown.lines().map(|s| s.to_string()).collect();
        let formatted_source_lines: Vec<String> =
            formatted_markdown.lines().map(|s| s.to_string()).collect();

        Self {
            markdown,
            formatted_markdown,
            markdown_path,
            raw_source_lines,
            formatted_source_lines,
            scroll_source: 0,
            scroll_rendered: 0,
            show_source: true,
            focus: Focus::Rendered,
            source_highlight: true,
            source_view: SourceView::Raw,
        }
    }

    fn active_source_text(&self) -> &str {
        match self.source_view {
            SourceView::Raw => self.markdown.as_str(),
            SourceView::Formatted => self.formatted_markdown.as_str(),
        }
    }

    fn active_source_lines(&self) -> &Vec<String> {
        match self.source_view {
            SourceView::Raw => &self.raw_source_lines,
            SourceView::Formatted => &self.formatted_source_lines,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Focus {
    Source,
    #[default]
    Rendered,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum SourceView {
    #[default]
    Raw,
    Formatted,
}

fn main() -> io::Result<()> {
    let _guard = TerminalGuard::enter()?;

    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let (markdown, markdown_path) = load_markdown();
    let mut app = App::new(markdown, markdown_path);

    loop {
        let size: Rect = terminal.size()?.into();
        let layout = compute_layout(size, app.show_source);
        let active_markdown = match app.source_view {
            SourceView::Raw => app.markdown.clone(),
            SourceView::Formatted => app.formatted_markdown.clone(),
        };
        let rendered: Text<'_> = ratatui_md::render(active_markdown.as_str());
        let rendered_line_count = rendered.lines.len() as u16;
        let source_line_count = app.active_source_lines().len() as u16;
        clamp_scrolls(&mut app, &layout, source_line_count, rendered_line_count);

        terminal.draw(|frame| {
            let source_text = app.active_source_text();
            let source = if app.source_highlight {
                ratatui_md::render_source(source_text)
            } else {
                Text::from(
                    app.active_source_lines()
                        .iter()
                        .map(|s| Line::from(s.as_str()))
                        .collect::<Vec<_>>(),
                )
            };

            draw_ui(frame, &app, &layout, &source, &rendered)
        })?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Up | KeyCode::Char('k') => scroll_active(&mut app, -1),
                    KeyCode::Down | KeyCode::Char('j') => scroll_active(&mut app, 1),
                    KeyCode::Char('h') => {
                        app.source_highlight = !app.source_highlight;
                    }
                    KeyCode::Char('f') => {
                        app.source_view = match app.source_view {
                            SourceView::Raw => SourceView::Formatted,
                            SourceView::Formatted => SourceView::Raw,
                        };
                    }
                    KeyCode::Char('s') => {
                        app.show_source = !app.show_source;
                        if !app.show_source {
                            app.focus = Focus::Rendered;
                            app.scroll_source = 0;
                        }
                    }
                    KeyCode::Tab => {
                        if app.show_source {
                            app.focus = match app.focus {
                                Focus::Source => Focus::Rendered,
                                Focus::Rendered => Focus::Source,
                            };
                        } else {
                            app.focus = Focus::Rendered;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}

fn draw_ui(
    frame: &mut ratatui::Frame,
    app: &App,
    layout: &LayoutInfo,
    source: &Text<'_>,
    rendered: &Text<'_>,
) {
    let focus = match app.focus {
        Focus::Source => "source",
        Focus::Rendered => "rendered",
    };
    let source_view = match app.source_view {
        SourceView::Raw => "raw",
        SourceView::Formatted => "formatted",
    };
    let source_path = app
        .markdown_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "examples/demo.md".to_string());

    let mut flags = String::new();
    if cfg!(feature = "fenced-code-highlight") {
        flags.push_str("fenced-code-highlight ");
    }
    if flags.is_empty() {
        flags.push_str("no-features ");
    }

    let source_hl = if app.source_highlight { "on" } else { "off" };

    let header = Paragraph::new(Line::from(vec![
        Span::styled("ratatui-md demo", Style::new().bold()),
        Span::raw("  "),
        Span::styled(format!("focus={focus}"), Style::new().fg(Color::LightCyan)),
        Span::raw("  "),
        Span::styled(
            format!("source_hl={source_hl}"),
            Style::new().fg(Color::DarkGray),
        ),
        Span::raw("  "),
        Span::styled(
            format!("source_view={source_view}"),
            Style::new().fg(Color::DarkGray),
        ),
        Span::raw("  "),
        Span::styled(flags, Style::new().fg(Color::DarkGray)),
        Span::styled(source_path, Style::new().fg(Color::DarkGray)),
    ]));
    frame.render_widget(header, layout.header);

    let footer = Paragraph::new(Line::from(vec![
        Span::styled("q", Style::new().bold()),
        Span::raw(" quit  "),
        Span::styled("j/k", Style::new().bold()),
        Span::raw(" or "),
        Span::styled("↑/↓", Style::new().bold()),
        Span::raw(" scroll  "),
        Span::styled("Tab", Style::new().bold()),
        Span::raw(" focus  "),
        Span::styled("h", Style::new().bold()),
        Span::raw(" source highlight  "),
        Span::styled("s", Style::new().bold()),
        Span::raw(" source  "),
        Span::styled("f", Style::new().bold()),
        Span::raw(" format  "),
    ]))
    .style(Style::new().fg(Color::DarkGray));
    frame.render_widget(footer, layout.footer);

    if let Some(source_area) = layout.source {
        let border_style = if app.focus == Focus::Source {
            Style::new().fg(Color::LightYellow)
        } else {
            Style::new()
        };

        let title = if app.source_highlight {
            match app.source_view {
                SourceView::Raw => "Source (highlight)",
                SourceView::Formatted => "Source (highlight, formatted)",
            }
        } else {
            match app.source_view {
                SourceView::Raw => "Source",
                SourceView::Formatted => "Source (formatted)",
            }
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(border_style)
            .title(title);
        let source_paragraph = Paragraph::new(source.clone())
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((app.scroll_source, 0));
        frame.render_widget(source_paragraph, source_area);
    }

    let border_style = if app.focus == Focus::Rendered {
        Style::new().fg(Color::LightYellow)
    } else {
        Style::new()
    };
    let mut title = "Rendered".to_string();
    if cfg!(feature = "fenced-code-highlight") {
        title.push_str(" (fenced-code-highlight)");
    }
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(title);
    let rendered_paragraph = Paragraph::new(rendered.clone())
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((app.scroll_rendered, 0));
    frame.render_widget(rendered_paragraph, layout.rendered);
}

fn scroll_active(app: &mut App, delta: i32) {
    let scroll = match app.focus {
        Focus::Source => &mut app.scroll_source,
        Focus::Rendered => &mut app.scroll_rendered,
    };
    if delta >= 0 {
        *scroll = scroll.saturating_add(delta as u16);
    } else {
        *scroll = scroll.saturating_sub((-delta) as u16);
    }
}

fn clamp_scrolls(
    app: &mut App,
    layout: &LayoutInfo,
    source_line_count: u16,
    rendered_line_count: u16,
) {
    if layout.source.is_none() {
        app.focus = Focus::Rendered;
        app.scroll_source = 0;
    }

    let source_max = max_scroll(source_line_count, layout.source_viewport_height);
    let rendered_max = max_scroll(rendered_line_count, layout.rendered_viewport_height);

    app.scroll_source = app.scroll_source.min(source_max);
    app.scroll_rendered = app.scroll_rendered.min(rendered_max);
}

fn max_scroll(content_lines: u16, viewport_height: u16) -> u16 {
    if viewport_height == 0 {
        return content_lines;
    }
    content_lines.saturating_sub(viewport_height)
}

struct LayoutInfo {
    header: Rect,
    footer: Rect,
    source: Option<Rect>,
    rendered: Rect,
    source_viewport_height: u16,
    rendered_viewport_height: u16,
}

fn compute_layout(area: Rect, show_source: bool) -> LayoutInfo {
    let outer = area.inner(Margin::new(1, 1));
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(outer);
    let header = rows[0];
    let body = rows[1];
    let footer = rows[2];

    if show_source {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
            .split(body);
        let source = cols[0];
        let rendered = cols[1];
        LayoutInfo {
            header,
            footer,
            source: Some(source),
            rendered,
            source_viewport_height: source.height.saturating_sub(2),
            rendered_viewport_height: rendered.height.saturating_sub(2),
        }
    } else {
        LayoutInfo {
            header,
            footer,
            source: None,
            rendered: body,
            source_viewport_height: 0,
            rendered_viewport_height: body.height.saturating_sub(2),
        }
    }
}

fn load_markdown() -> (String, Option<PathBuf>) {
    let mut args = std::env::args().skip(1);
    if let Some(path) = args.next() {
        let path = PathBuf::from(path);
        if let Ok(s) = fs::read_to_string(&path) {
            return (s, Some(path));
        }
    }
    (include_str!("demo.md").to_string(), None)
}
