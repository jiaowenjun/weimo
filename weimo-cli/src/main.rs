use std::io;
use std::time::Duration;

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
use tokio::sync::mpsc;

mod api;
mod app;
mod application;
mod config;
mod domain;
mod keymap;
mod model;
mod persist;
mod ui;

use app::{App, EditorPresentation};
use application::{AppEvent, runtime::spawn_command_worker};

#[derive(Parser)]
#[command(version = env!("CARGO_PKG_VERSION"), long_version = None, about, long_about = None, disable_version_flag = true)]
struct Cli {
    #[arg(short = 'v', long = "version", action = clap::ArgAction::Version)]
    version: (),
}

#[tokio::main]
async fn main() -> Result<()> {
    Cli::parse();
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let (mut app, services) = App::new().await?;
    let size = terminal.size()?;
    let area = ratatui::layout::Rect::new(0, 0, size.width, size.height);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);
    let m = ui::measure_main_layout(chunks[0], &app.config.ui, app.memo_search_bar_visible());
    app.handle_event(AppEvent::Rendered(
        ui::UiMeasurements {
            main: Some(m),
            ..Default::default()
        }
        .into(),
    ))?;

    let res = run_app(&mut terminal, &mut app, services).await;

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

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    services: application::runtime::AppServices,
) -> Result<()> {
    let mut last_in_editor = false;
    let mut last_editor_mode: Option<ViMode> = None;
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<AppEvent>();
    let (command_tx, _worker_handle) = spawn_command_worker(services, event_tx.clone());
    spawn_input_reader(event_tx);
    dispatch_pending_commands(app, &command_tx)?;
    let mut tick = tokio::time::interval(Duration::from_millis(50));

    loop {
        let mut measurements = ui::UiMeasurements::default();
        terminal.draw(|f| {
            measurements = ui::draw(f, app);
        })?;
        app.handle_event(AppEvent::Rendered(measurements.into()))?;
        dispatch_pending_commands(app, &command_tx)?;

        let in_editor = app.state.editor.presentation != EditorPresentation::Hidden;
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

        if app.state.global.should_quit {
            return Ok(());
        }

        tokio::select! {
            maybe_event = event_rx.recv() => {
                let Some(event) = maybe_event else {
                    return Ok(());
                };
                app.handle_event(event)?;
                dispatch_pending_commands(app, &command_tx)?;
            }
            _ = tick.tick() => {
                app.handle_event(AppEvent::Tick)?;
            }
        }
    }
}

fn dispatch_pending_commands(
    app: &mut App,
    command_tx: &mpsc::UnboundedSender<application::Command>,
) -> Result<()> {
    for command in app.drain_commands() {
        command_tx
            .send(command)
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    }
    Ok(())
}

fn spawn_input_reader(event_tx: mpsc::UnboundedSender<AppEvent>) {
    std::thread::spawn(move || {
        loop {
            match event::read() {
                Ok(Event::Key(key)) => {
                    if event_tx.send(AppEvent::Key(key)).is_err() {
                        break;
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
    });
}
