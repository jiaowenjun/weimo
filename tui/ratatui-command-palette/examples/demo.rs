use std::io;
use std::time::Duration;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Layout},
    prelude::{Frame, Terminal},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Paragraph, StatefulWidget},
};
use ratatui_command_palette::{Command, CommandPalette, PaletteState};

struct App {
    state: PaletteState,
    show_palette: bool,
    should_exit: bool,
    last_selected: Option<&'static str>,
}

impl App {
    fn new() -> Self {
        let commands = sample_commands();
        Self {
            state: PaletteState::new(commands),
            show_palette: false,
            should_exit: false,
            last_selected: None,
        }
    }

    fn handle_key(&mut self, key: crossterm::event::KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        if self.show_palette {
            match self.state.handle_event(&key) {
                Some("") => self.show_palette = false,
                Some(id) => {
                    self.show_palette = false;
                    self.last_selected = Some(id);
                }
                None => {}
            }
        } else {
            match key.code {
                KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.show_palette = true;
                }
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.should_exit = true;
                }
                _ => {}
            }
        }
    }
}

fn sample_commands() -> Vec<Command> {
    vec![
        Command {
            id: "open_palette",
            name: "命令面板",
            description: Some("打开命令面板"),
            category: Some("全局"),
            shortcut: Some("Ctrl+P"),
        },
        Command {
            id: "toggle_help",
            name: "帮助",
            description: Some("打开/关闭帮助"),
            category: Some("帮助"),
            shortcut: Some("? / F1"),
        },
        Command {
            id: "refresh_all",
            name: "刷新",
            description: Some("刷新标签与笔记"),
            category: Some("同步"),
            shortcut: Some("r"),
        },
        Command {
            id: "new_memo",
            name: "新建笔记",
            description: Some("创建一条新笔记"),
            category: Some("笔记"),
            shortcut: Some("n"),
        },
        Command {
            id: "edit_memo",
            name: "编辑笔记",
            description: Some("编辑当前笔记"),
            category: Some("笔记"),
            shortcut: Some("e"),
        },
        Command {
            id: "delete_memo",
            name: "删除笔记",
            description: Some("删除当前笔记"),
            category: Some("笔记"),
            shortcut: Some("d"),
        },
        Command {
            id: "logout",
            name: "退出登录",
            description: Some("清除本地登录信息"),
            category: Some("账号"),
            shortcut: Some("L"),
        },
        Command {
            id: "focus_tags",
            name: "聚焦标签",
            description: Some("切换到标签面板"),
            category: Some("焦点"),
            shortcut: Some("t"),
        },
        Command {
            id: "focus_memos",
            name: "聚焦笔记",
            description: Some("切换到笔记列表"),
            category: Some("焦点"),
            shortcut: Some("m"),
        },
        Command {
            id: "focus_preview",
            name: "聚焦预览",
            description: Some("切换到预览面板"),
            category: Some("焦点"),
            shortcut: Some("Tab"),
        },
    ]
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    loop {
        terminal.draw(|f| {
            if app.show_palette {
                CommandPalette.render(f.area(), f.buffer_mut(), &mut app.state);
            } else {
                draw_main(f, app.last_selected);
            }
        })?;

        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                app.handle_key(key);
                if app.should_exit {
                    break;
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn draw_main(f: &mut Frame<'_>, last_selected: Option<&'static str>) {
    let area = f.area();

    let block = Block::default()
        .title(" Command Palette Demo ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded);
    f.render_widget(&block, area);

    let inner = block.inner(area);
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(8),
    ])
    .split(inner);

    let title_style = Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "Command Palette Demo",
            title_style,
        ))),
        chunks[0],
    );

    let mut content: Vec<Line> = Vec::new();
    content.push(Line::from("Press Ctrl+P to open command palette"));
    content.push(Line::from(""));

    if let Some(id) = last_selected {
        content.push(Line::from(Span::styled(
            "Last Selected:",
            Style::default().add_modifier(Modifier::BOLD),
        )));
        content.push(Line::from(format!("  ID: {}", id)));
    } else {
        content.push(Line::from(Span::styled(
            "未选中任何命令",
            Style::default().fg(Color::DarkGray),
        )));
    }

    content.push(Line::from(""));
    content.push(Line::from(Span::styled(
        "Shortcuts:",
        Style::default().add_modifier(Modifier::BOLD),
    )));
    content.push(Line::from("  Ctrl+P  - Open palette"));
    content.push(Line::from("  Ctrl+C  - Exit"));

    f.render_widget(Paragraph::new(Text::from(content)), chunks[1]);

    let status_style = Style::default().fg(Color::Green);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled("Ready", status_style))),
        chunks[2],
    );
}
