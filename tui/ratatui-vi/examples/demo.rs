#[cfg(feature = "tui")]
fn main() -> std::io::Result<()> {
    real::main()
}

#[cfg(not(feature = "tui"))]
fn main() {
    eprintln!("该示例需要启用 feature: tui");
    eprintln!("运行：cargo run --example demo --features \"tui\"");
}

#[cfg(feature = "tui")]
mod real {
    use std::{
        cell::RefCell,
        fs, io,
        path::PathBuf,
        time::{Duration, Instant},
    };

    use crossterm::{
        cursor::{SetCursorStyle, Show},
        event::{
            self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent,
            KeyEventKind, KeyModifiers,
        },
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    };
    use ratatui::{
        backend::CrosstermBackend,
        layout::{Constraint, Direction, Layout, Rect},
        style::{Color, Style},
        text::{Line, Text},
        widgets::{Block, Clear, Paragraph},
        Frame, Terminal,
    };
    use ratatui_md::{format, render_source};
    use ratatui_vi::{
        Config, CursorBlink, SourceHighlightHook, StyledSpan, TextView, Textarea, TextareaCache,
        ViEditor, ViEffect, ViKey, ViMode,
    };

    type MarkdownHighlighter = SourceHighlightHook<for<'a> fn(&'a str) -> Text<'a>>;

    struct TerminalGuard;

    impl TerminalGuard {
        fn new() -> io::Result<Self> {
            enable_raw_mode()?;
            let mut stdout = io::stdout();
            execute!(stdout, EnterAlternateScreen, EnableBracketedPaste)?;
            Ok(Self)
        }
    }

    impl Drop for TerminalGuard {
        fn drop(&mut self) {
            let _ = disable_raw_mode();
            let mut stdout = io::stdout();
            let _ = execute!(
                stdout,
                DisableBracketedPaste,
                LeaveAlternateScreen,
                SetCursorStyle::DefaultUserShape,
                Show
            );
        }
    }

    pub fn main() -> io::Result<()> {
        let save_path = parse_save_path();
        let cfg = Config::load_default()?;

        let _guard = TerminalGuard::new()?;
        let stdout = io::stdout();
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let mut app = App::new(save_path, cfg);
        run(&mut terminal, &mut app)
    }

    struct App {
        editor: ViEditor,
        status: String,
        help_open: bool,
        confirm_discard: bool,
        line_numbers: bool,
        markdown_highlight: bool,
        markdown_highlighter: RefCell<MarkdownHighlighter>,
        save_path: PathBuf,
        cursor_blink: CursorBlink,
        textarea_cache: TextareaCache,
    }

    impl App {
        fn new(save_path: PathBuf, cfg: Config) -> Self {
            let seed = include_str!("demo.md");
            let cursor_blink = cfg
                .tui
                .as_ref()
                .map(|tui| CursorBlink::new(Duration::from_millis(tui.cursor_blink_ms)))
                .unwrap_or_default();
            Self {
                editor: ViEditor::from_text(seed)
                    .with_format_hook(format)
                    .with_editor_config(cfg.editor),
                status: String::from(
                    "F1/? 帮助  Ctrl+S 保存  :w/:q/:wq  Ctrl+F 格式化  Ctrl+L 行号  Ctrl+C 退出",
                ),
                help_open: false,
                confirm_discard: false,
                line_numbers: true,
                markdown_highlight: true,
                markdown_highlighter: RefCell::new(SourceHighlightHook::new(render_source)),
                save_path,
                cursor_blink,
                textarea_cache: TextareaCache::default(),
            }
        }

        fn toggle_markdown_highlight(&mut self) {
            self.markdown_highlight = !self.markdown_highlight;
            self.status = format!(
                "Markdown 高亮：{}",
                if self.markdown_highlight { "ON" } else { "OFF" }
            );
            if self.markdown_highlight {
                self.markdown_highlighter.borrow_mut().reset();
            }
        }
    }

    fn parse_save_path() -> PathBuf {
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            if arg == "--file" {
                if let Some(p) = args.next() {
                    return PathBuf::from(p);
                }
            }
        }
        PathBuf::from("demo.txt")
    }

    struct DemoView<'a> {
        editor: &'a ViEditor,
        markdown_enabled: bool,
        markdown_highlighter: &'a RefCell<MarkdownHighlighter>,
    }

    impl TextView for DemoView<'_> {
        fn lines(&self) -> &[String] {
            self.editor.buffer().lines()
        }

        fn cursor(&self) -> (usize, usize) {
            self.editor.buffer().cursor()
        }

        fn selection(&self) -> Option<ratatui_vi::Selection> {
            TextView::selection(self.editor)
        }

        fn content_revision(&self) -> u64 {
            self.editor.buffer().revision()
        }

        fn search_pattern(&self) -> Option<&str> {
            self.editor.search_pattern_for_highlight()
        }

        fn highlight_query(&self) -> Option<ratatui_vi::HighlightQuery<'_>> {
            self.editor.highlight_query()
        }

        fn find_target(&self) -> Option<char> {
            self.editor.last_find_target()
        }

        fn syntax_spans(&self, out: &mut Vec<StyledSpan>, line_idx: usize) {
            if !self.markdown_enabled {
                return;
            }
            let rev = self.editor.buffer().revision();
            let expected_lines = self.editor.buffer().lines().len();
            let mut highlighter = self.markdown_highlighter.borrow_mut();
            highlighter.update_with(rev, expected_lines, || self.editor.buffer().text());
            highlighter.append_line_spans(out, line_idx);
        }
    }

    fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> io::Result<()> {
        let tick_rate = Duration::from_millis(50);
        apply_cursor_style(terminal, app.editor.mode())?;
        loop {
            terminal.draw(|f| render(f, app))?;

            if event::poll(tick_rate)? {
                match event::read()? {
                    Event::Key(ke) => {
                        if ke.kind == KeyEventKind::Press {
                            let mode_before = app.editor.mode();
                            if handle_key(app, ke)? {
                                return Ok(());
                            }
                            apply_cursor_style_if_mode_changed(terminal, &app.editor, mode_before)?;
                        }
                    }
                    Event::Paste(text) => {
                        let mode_before = app.editor.mode();
                        let effects = app.editor.handle_paste(&text);
                        if handle_effects(app, effects)? {
                            return Ok(());
                        }
                        apply_cursor_style_if_mode_changed(terminal, &app.editor, mode_before)?;
                    }
                    _ => {}
                }
            }
        }
    }

    fn apply_cursor_style_if_mode_changed(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        editor: &ViEditor,
        mode_before: ViMode,
    ) -> io::Result<()> {
        let mode_after = editor.mode();
        if mode_before != mode_after {
            apply_cursor_style(terminal, mode_after)?;
        }
        Ok(())
    }

    fn apply_cursor_style(
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
        mode: ViMode,
    ) -> io::Result<()> {
        let style = match mode {
            ViMode::Insert => SetCursorStyle::SteadyBar,
            ViMode::Normal | ViMode::Cmdline | ViMode::VisualLine | ViMode::VisualChar => {
                SetCursorStyle::DefaultUserShape
            }
        };
        execute!(terminal.backend_mut(), style)?;
        Ok(())
    }

    fn handle_key(app: &mut App, ke: KeyEvent) -> io::Result<bool> {
        if let Some(exit) = handle_global_quit(app, &ke) {
            return Ok(exit);
        }
        if handle_help_modal(app, &ke) {
            return Ok(false);
        }
        if let Some(exit) = handle_confirm_modal(app, &ke) {
            return Ok(exit);
        }
        if handle_app_shortcuts(app, &ke) {
            return Ok(false);
        }

        let effects = app.editor.handle_key(ViKey::from(ke));
        handle_effects(app, effects)
    }

    fn handle_global_quit(app: &mut App, ke: &KeyEvent) -> Option<bool> {
        if ke.code != KeyCode::Char('c') || !ke.modifiers.contains(KeyModifiers::CONTROL) {
            return None;
        }
        if app.confirm_discard {
            return Some(true);
        }
        if app.editor.dirty() {
            app.confirm_discard = true;
            return Some(false);
        }
        Some(true)
    }

    fn handle_help_modal(app: &mut App, ke: &KeyEvent) -> bool {
        if !app.help_open {
            return false;
        }
        if matches!(
            ke.code,
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') | KeyCode::Char('?')
        ) {
            app.help_open = false;
        }
        true
    }

    fn handle_confirm_modal(app: &mut App, ke: &KeyEvent) -> Option<bool> {
        if !app.confirm_discard {
            return None;
        }
        match ke.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => Some(true),
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                app.confirm_discard = false;
                app.status = String::from("已取消退出");
                Some(false)
            }
            _ => Some(false),
        }
    }

    fn handle_app_shortcuts(app: &mut App, ke: &KeyEvent) -> bool {
        match ke.code {
            KeyCode::F(1) => {
                app.help_open = !app.help_open;
                true
            }
            KeyCode::Char('?')
                if ke.modifiers.is_empty() && app.editor.mode() == ViMode::Normal =>
            {
                app.help_open = !app.help_open;
                true
            }
            KeyCode::Char('l') if ke.modifiers.contains(KeyModifiers::CONTROL) => {
                app.line_numbers = !app.line_numbers;
                true
            }
            KeyCode::Char('h') if ke.modifiers.contains(KeyModifiers::CONTROL) => {
                app.toggle_markdown_highlight();
                true
            }
            KeyCode::Backspace
                if ke.modifiers.is_empty() && app.editor.mode() == ViMode::Normal =>
            {
                app.toggle_markdown_highlight();
                true
            }
            _ => false,
        }
    }

    fn handle_effects(app: &mut App, effects: Vec<ViEffect>) -> io::Result<bool> {
        for eff in effects {
            match eff {
                ViEffect::RequestExit => return Ok(true),
                ViEffect::RequestSave { exit_after } => {
                    match fs::write(&app.save_path, app.editor.buffer().text()) {
                        Ok(()) => {
                            app.editor.clear_dirty();
                            app.status = format!("已保存到 {}", app.save_path.display());
                            if exit_after {
                                return Ok(true);
                            }
                        }
                        Err(e) => {
                            app.status = format!("保存失败: {}", e);
                        }
                    }
                }
                ViEffect::OpenConfirmDiscard => {
                    app.confirm_discard = true;
                }
                ViEffect::Status(msg) => {
                    app.status = msg;
                }
            }
        }

        Ok(false)
    }

    fn render(f: &mut Frame, app: &mut App) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(1)])
            .split(f.area());

        let cursor_visible = app
            .cursor_blink
            .visible(app.editor.last_input_at(), Instant::now());

        let insert_mode = app.editor.mode() == ViMode::Insert;
        let modal_open = app.help_open || app.confirm_discard;
        let view = DemoView {
            editor: &app.editor,
            markdown_enabled: app.markdown_highlight,
            markdown_highlighter: &app.markdown_highlighter,
        };
        let textarea = Textarea::new(&view)
            .block(Block::bordered().title(editor_title(app)))
            .cursor_visible(!insert_mode && cursor_visible)
            .line_numbers(app.line_numbers);
        let cursor_pos = if insert_mode && cursor_visible && !modal_open {
            textarea.cursor_position_with_cache(chunks[0], &mut app.textarea_cache)
        } else {
            None
        };
        f.render_stateful_widget(textarea, chunks[0], &mut app.textarea_cache);
        if let Some(pos) = cursor_pos {
            f.set_cursor_position(pos);
        }

        let status = Paragraph::new(app.status.as_str())
            .style(Style::default().fg(Color::Black).bg(Color::White));
        f.render_widget(status, chunks[1]);

        if app.help_open {
            render_popup(f, centered_rect(80, 80, f.area()), "帮助", help_text(app));
        }

        if app.confirm_discard {
            render_popup(f, centered_rect(60, 25, f.area()), "确认", confirm_text());
        }
    }

    fn render_popup(f: &mut Frame, area: Rect, title: &str, text: Text<'static>) {
        f.render_widget(Clear, area);
        let popup = Paragraph::new(text).block(Block::bordered().title(title));
        f.render_widget(popup, area);
    }

    fn editor_title(app: &App) -> String {
        let (row, col) = app.editor.buffer().cursor();
        let dirty = if app.editor.dirty() { "*" } else { "" };
        let mode = match app.editor.mode() {
            ViMode::Normal => "NORMAL",
            ViMode::Insert => "INSERT",
            ViMode::Cmdline => "CMDLINE",
            ViMode::VisualLine => "VISUAL-LINE",
            ViMode::VisualChar => "VISUAL",
        };
        let cmd = if app.editor.mode() == ViMode::Cmdline {
            let prefix = app.editor.cmdline_prefix().unwrap_or(':');
            format!(" {}{}", prefix, app.editor.cmdline())
        } else {
            String::new()
        };
        format!("{}{}  Ln {} Col {}{}", mode, dirty, row + 1, col + 1, cmd)
    }

    fn help_text(app: &App) -> Text<'static> {
        let mut lines: Vec<Line<'static>> = [
            "应用层：",
            "  F1 / ?(Normal)    打开/关闭帮助",
            "  Ctrl+C            退出",
            "  Ctrl+F            格式化 Markdown",
            "  Ctrl+L            切换行号",
            "  Ctrl+H            切换 Markdown 高亮",
        ]
        .into_iter()
        .map(Line::from)
        .collect();
        lines.push(Line::from(format!(
            "  --file <path>     保存路径（当前：{}）",
            app.save_path.display()
        )));
        lines.extend(
            [
                "",
                "ViEditor：",
                "  Normal：h/j/k/l 或方向键，0 $ ^，w e b，gg G，{ } %",
                "          dd dw de d$，yy yw ye y$，p P，x，r<char>",
                "          u 撤销，Ctrl+R 重做",
                "  Insert：i a A I o O S，Esc 返回",
                "  Cmdline：:w :q :wq，Esc 取消",
                "",
                "退出帮助：Esc / Enter / q / ?",
            ]
            .into_iter()
            .map(Line::from),
        );
        Text::from(lines)
    }

    fn confirm_text() -> Text<'static> {
        Text::from(vec![
            Line::from("检测到未保存更改。"),
            Line::from(""),
            Line::from("y  丢弃并退出"),
            Line::from("n  取消"),
            Line::from("Esc  取消"),
        ])
    }

    fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
        let popup_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ])
            .split(r);

        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ])
            .split(popup_layout[1])[1]
    }
}
