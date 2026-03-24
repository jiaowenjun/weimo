use std::io;

use anyhow::Result;
use clap::Parser;
use crossterm::{
    cursor::SetCursorStyle,
    event::{self, DisableMouseCapture, EnableMouseCapture, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
};
use ratatui_vi::ViMode;

mod api;
mod app;
mod application;
mod config;
mod domain;
mod keymap;
mod model;
mod persist;
mod ui;

use app::{App, Screen};

#[derive(Parser)]
#[command(version = env!("CARGO_PKG_VERSION"), long_version = None, about, long_about = None, disable_version_flag = true)]
struct Cli {
    #[arg(short = 'v', long = "version", action = clap::ArgAction::Version)]
    version: (),
}

fn main() -> Result<()> {
    Cli::parse();
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::new()?;
    let size = terminal.size()?;
    let area = ratatui::layout::Rect::new(0, 0, size.width, size.height);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);
    let m = ui::measure_main_layout(chunks[0], &app.config.ui);
    app.layout.main.memo_list_visible_rows = m.memo_list_visible_rows;
    app.layout.main.sidebar_allowed_by_width = m.sidebar_allowed_by_width;
    if !app.layout.main.sidebar_allowed_by_width && app.state.main.focus == app::Focus::Tags {
        app.state.main.focus = app::Focus::Memos;
    }
    app.run_pending()?;

    let res = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        SetCursorStyle::DefaultUserShape,
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    res
}

fn apply_cursor_style(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    mode: ViMode,
) -> io::Result<()> {
    let style = match mode {
        ViMode::Insert => SetCursorStyle::SteadyBar,
        _ => SetCursorStyle::DefaultUserShape,
    };
    execute!(terminal.backend_mut(), style)?;
    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> Result<()> {
    let mut last_in_editor = false;
    let mut last_editor_mode: Option<ViMode> = None;

    loop {
        let mut measurements = ui::UiMeasurements::default();
        terminal.draw(|f| {
            measurements = ui::draw(f, app);
        })?;
        if let Some(m) = measurements.main {
            app.layout.main.memo_list_visible_rows = m.memo_list_visible_rows;
            app.layout.main.sidebar_allowed_by_width = m.sidebar_allowed_by_width;
            if !app.layout.main.sidebar_allowed_by_width && app.state.main.focus == app::Focus::Tags
            {
                app.state.main.focus = app::Focus::Memos;
            }
        }
        if let Some(max_scroll) = measurements.help_max_scroll
            && let Some(h) = app.state.global.overlays.help_mut()
        {
            h.max_scroll = max_scroll;
            h.scroll = h.scroll.min(max_scroll);
        }
        if let Some(max_scroll) = measurements.memo_preview_max_scroll
            && let Some(p) = app.state.global.overlays.memo_preview_mut()
        {
            p.max_scroll = max_scroll;
            p.scroll = p.scroll.min(max_scroll);
        }
        if app.state.global.should_quit {
            return Ok(());
        }

        if event::poll(std::time::Duration::from_millis(50))?
            && let Event::Key(key) = event::read()?
        {
            app.on_key(key)?;
            app.run_pending()?;
        }

        let in_editor = app.state.global.screen == Screen::Editor;
        if in_editor {
            let mode = app.state.editor.vim.mode();
            if !last_in_editor || last_editor_mode != Some(mode) {
                apply_cursor_style(terminal, mode)?;
                last_in_editor = true;
                last_editor_mode = Some(mode);
            }
        } else if last_in_editor {
            execute!(terminal.backend_mut(), SetCursorStyle::DefaultUserShape)?;
            last_in_editor = false;
            last_editor_mode = None;
        }
    }
}
