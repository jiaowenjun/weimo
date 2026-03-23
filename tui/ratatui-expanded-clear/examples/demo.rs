use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Clear, Widget},
    Frame, Terminal,
};
use ratatui_expanded_clear::ExpandedClear;

#[derive(Clone, Copy, Debug)]
enum Mode {
    Direct,
    ClearArea,
    ExpandedClear,
}

impl Mode {
    fn next(self) -> Self {
        match self {
            Self::Direct => Self::ClearArea,
            Self::ClearArea => Self::ExpandedClear,
            Self::ExpandedClear => Self::Direct,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::ClearArea => "clear(area)",
            Self::ExpandedClear => "expanded_clear",
        }
    }
}

struct App {
    quit: bool,
    mode: Mode,
    expand: u16,
    popup_x: u16,
    popup_y: u16,
}

impl App {
    fn new() -> Self {
        Self {
            quit: false,
            mode: Mode::ExpandedClear,
            expand: 1,
            popup_x: 4,
            popup_y: 2,
        }
    }
}

struct Background {
    tick: u64,
}

impl Widget for Background {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let colors = [
            Color::DarkGray,
            Color::Blue,
            Color::Green,
            Color::Magenta,
            Color::Cyan,
            Color::Yellow,
        ];
        for y in 0..area.height {
            for x in 0..area.width {
                let gx = area.x.saturating_add(x);
                let gy = area.y.saturating_add(y);
                let idx = ((gx as u64)
                    .wrapping_add((gy as u64).wrapping_mul(3))
                    .wrapping_add(self.tick / 4)) as usize
                    % colors.len();
                let ch = (b'a' + (idx as u8)) as char;
                buf[(gx, gy)].set_char(ch).set_style(Style::default().fg(colors[idx]));
            }
        }
    }
}

struct RestoreTerminal;

impl Drop for RestoreTerminal {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let _restore = RestoreTerminal;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    terminal.show_cursor()?;
    res
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> io::Result<()> {
    let mut tick: u64 = 0;
    let tick_rate = Duration::from_millis(33);
    let mut last_tick = Instant::now();

    while !app.quit {
        terminal.draw(|f| ui(f, app, tick))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => app.quit = true,
                    KeyCode::Char('m') => app.mode = app.mode.next(),
                    KeyCode::Char('[') => app.expand = app.expand.saturating_sub(1),
                    KeyCode::Char(']') => app.expand = app.expand.saturating_add(1),
                    KeyCode::Left => app.popup_x = app.popup_x.saturating_sub(1),
                    KeyCode::Right => app.popup_x = app.popup_x.saturating_add(1),
                    KeyCode::Up => app.popup_y = app.popup_y.saturating_sub(1),
                    KeyCode::Down => app.popup_y = app.popup_y.saturating_add(1),
                    _ => {}
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            tick = tick.wrapping_add(1);
            last_tick = Instant::now();
        }
    }

    Ok(())
}

fn ui(f: &mut Frame<'_>, app: &mut App, tick: u64) {
    let bounds = f.area();
    if bounds.width == 0 || bounds.height == 0 {
        return;
    }

    let (status_area, content_bounds) = if bounds.height > 1 {
        (
            Rect {
                x: bounds.x,
                y: bounds.y,
                width: bounds.width,
                height: 1,
            },
            Rect {
                x: bounds.x,
                y: bounds.y.saturating_add(1),
                width: bounds.width,
                height: bounds.height.saturating_sub(1),
            },
        )
    } else {
        (bounds, Rect::default())
    };

    f.render_widget(
        Block::default()
            .borders(Borders::NONE)
            .title(format!(
                "m:mode({})  []:expand({})  arrows:move  q/esc:quit",
                app.mode.label(),
                app.expand
            )),
        status_area,
    );

    if content_bounds.width == 0 || content_bounds.height == 0 {
        return;
    }

    f.render_widget(Background { tick }, content_bounds);

    let popup_width = content_bounds.width.min(42).max(6);
    let popup_height = content_bounds.height.min(10).max(3);
    let max_x = content_bounds
        .x
        .saturating_add(content_bounds.width)
        .saturating_sub(popup_width);
    let max_y = content_bounds
        .y
        .saturating_add(content_bounds.height)
        .saturating_sub(popup_height);

    app.popup_x = app.popup_x.clamp(content_bounds.x, max_x);
    app.popup_y = app.popup_y.clamp(content_bounds.y, max_y);

    let popup_area = Rect {
        x: app.popup_x,
        y: app.popup_y,
        width: popup_width,
        height: popup_height,
    };

    match app.mode {
        Mode::Direct => {
            f.render_widget(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Popup (no clear)"),
                popup_area,
            );
        }
        Mode::ClearArea => {
            f.render_widget(Clear, popup_area);
            f.render_widget(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Popup (Clear area)"),
                popup_area,
            );
        }
        Mode::ExpandedClear => {
            f.render_widget(
                ExpandedClear::new(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Popup (ExpandedClear)"),
                )
                .bounds(content_bounds)
                .expand(app.expand, app.expand, app.expand, app.expand),
                popup_area,
            );
        }
    }
}
