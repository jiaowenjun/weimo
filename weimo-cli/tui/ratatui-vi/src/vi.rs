use std::sync::Arc;
use std::time::Instant;

use crate::tui::ratatui_vi::command::{CmdlineKind, Command};
use crate::tui::ratatui_vi::config::EditorConfig;
use crate::tui::ratatui_vi::core::TextBuffer;
use crate::tui::ratatui_vi::parser::parse_key;

mod cmdline;
mod dispatch;
mod input;
mod insert;
mod ops;
mod repeat;
mod selection_utils;
mod session;
mod undo;
mod visual;

pub use input::{Modifiers, ViKey, ViKeyCode};

use session::ViSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViMode {
    Normal,
    Insert,
    Cmdline,
    VisualLine,
    VisualChar,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViEffect {
    RequestSave { exit_after: bool },
    RequestExit,
    OpenConfirmDiscard,
    Status(String),
}

type FormatHook = Arc<dyn Fn(&str) -> String + Send + Sync + 'static>;

#[derive(Clone, Default)]
pub struct ViEditor {
    buffer: TextBuffer,
    session: ViSession,
    config: EditorConfig,
    format_hook: Option<FormatHook>,
}

impl std::fmt::Debug for ViEditor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ViEditor")
            .field("buffer", &self.buffer)
            .field("session", &self.session)
            .field("format_hook", &self.format_hook.as_ref().map(|_| "<hook>"))
            .finish()
    }
}

impl ViEditor {
    pub fn from_text(text: &str) -> Self {
        Self {
            buffer: TextBuffer::from_text(text),
            ..Self::default()
        }
    }

    pub fn with_editor_config(mut self, config: EditorConfig) -> Self {
        self.config = config;
        self
    }

    pub fn set_editor_config(&mut self, config: EditorConfig) {
        self.config = config;
    }

    pub fn with_format_hook<F>(mut self, hook: F) -> Self
    where
        F: Fn(&str) -> String + Send + Sync + 'static,
    {
        self.set_format_hook(hook);
        self
    }

    pub fn set_format_hook<F>(&mut self, hook: F)
    where
        F: Fn(&str) -> String + Send + Sync + 'static,
    {
        self.format_hook = Some(Arc::new(hook));
    }

    pub fn clear_format_hook(&mut self) {
        self.format_hook = None;
    }

    pub fn buffer(&self) -> &TextBuffer {
        &self.buffer
    }

    pub fn buffer_mut(&mut self) -> &mut TextBuffer {
        &mut self.buffer
    }

    pub fn replace_text(&mut self, text: &str) {
        let snapshot = self.buffer.clone();
        let (row, col) = self.buffer.cursor();

        self.buffer = TextBuffer::from_text(text);
        self.buffer.set_cursor(row, col);
        self.commit_snapshot(snapshot);
    }

    pub fn mode(&self) -> ViMode {
        self.session.mode
    }

    pub fn cmdline(&self) -> &str {
        &self.session.cmdline
    }

    pub fn cmdline_prefix(&self) -> Option<char> {
        if self.session.mode != ViMode::Cmdline {
            return None;
        }
        match self.session.cmdline_kind {
            CmdlineKind::Ex => Some(':'),
            CmdlineKind::Search(_) => Some('/'),
        }
    }

    pub fn last_search_pattern(&self) -> Option<&str> {
        if !self.session.search_highlight {
            return None;
        }
        self.session
            .last_search
            .as_ref()
            .map(|state| state.pattern.as_str())
    }

    pub fn search_pattern_for_highlight(&self) -> Option<&str> {
        if self.session.mode == ViMode::Cmdline
            && matches!(self.session.cmdline_kind, CmdlineKind::Search(_))
        {
            let pat = self.session.cmdline.trim();
            if pat.is_empty() {
                return None;
            }
            return Some(pat);
        }
        self.last_search_pattern()
    }

    pub fn last_find_target(&self) -> Option<char> {
        if !self.session.find_highlight {
            return None;
        }
        self.session.last_find.map(|f| f.target)
    }

    pub fn dirty(&self) -> bool {
        self.session.dirty
    }

    pub fn last_input_at(&self) -> Instant {
        self.session.last_input_at
    }

    pub fn clear_dirty(&mut self) {
        self.session.dirty = false;
    }

    pub fn handle_key(&mut self, key: ViKey) -> Vec<ViEffect> {
        self.session.last_input_at = Instant::now();

        if self.config.shortcuts.save.matches_current_platform(key) {
            return vec![ViEffect::RequestSave { exit_after: false }];
        }

        if self.config.shortcuts.format.matches_current_platform(key)
            && self.session.mode == ViMode::Normal
        {
            return self.format_buffer();
        }

        if key.code == ViKeyCode::Char('r')
            && key.modifiers.ctrl
            && self.session.mode == ViMode::Normal
        {
            return self.execute(Command::Redo, true);
        }

        let Some(cmd) = parse_key(self.session.mode, key, &mut self.session.input) else {
            return Vec::new();
        };
        self.execute(cmd, true)
    }

    fn format_buffer(&mut self) -> Vec<ViEffect> {
        let Some(hook) = self.format_hook.clone() else {
            return vec![ViEffect::Status(String::from("未配置格式化"))];
        };

        let before = self.buffer.text();
        let after = hook(before.as_str());
        if after == before {
            return vec![ViEffect::Status(String::from("已格式化（无变化）"))];
        }

        self.replace_text(after.as_str());
        vec![ViEffect::Status(String::from("已格式化"))]
    }
}

#[cfg(test)]
mod tests;
