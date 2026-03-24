use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

use crate::model::{Memo, MemoId, Stats, TreeMeta, User};
use ratatui::text::Text;
use ratatui_vi::{SourceHighlightHook, ViEditor};

use crate::app::{EditKind, Focus, Screen, overlay::OverlayStack};

pub type MarkdownHighlighter = SourceHighlightHook<for<'a> fn(&'a str) -> Text<'a>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveOnSuccess {
    Stay,
    Exit,
}

#[derive(Debug, Clone)]
pub struct MemoListEntry {
    pub id: MemoId,
    pub date: String,
    pub preview: String,
}

pub struct AppState {
    pub global: GlobalState,
    pub login: LoginState,
    pub register: RegisterState,
    pub main: MainState,
    pub editor: EditorState,
}

pub struct GlobalState {
    pub screen: Screen,
    pub should_quit: bool,
    pub overlays: OverlayStack,
    pub status: String,
    pub me: Option<User>,
}

pub struct LoginState {
    pub username: String,
    pub password: String,
    pub focus: usize,
}

pub struct RegisterState {
    pub username: String,
    pub password: String,
    pub nickname: String,
    pub focus: usize,
}

pub struct MainState {
    pub focus: Focus,
    pub sidebar_visible: bool,
    pub stats: Option<Stats>,
    pub tag_meta: Option<TreeMeta>,
    pub selected_tag: String,
    pub memos: Vec<MemoListEntry>,
    pub selected_memo_row: Option<usize>,
    pub memo_cache: HashMap<MemoId, Memo>,
    pub memo: Option<Memo>,
    pub pending_open_overlay_preview: Option<MemoId>,
    pub pending_open_overlay_preview_after_page_load: Option<MemoId>,
    pub memo_ids_all: Vec<MemoId>,
    pub memos_loaded: usize,
    pub pending_g_at: Option<Instant>,
}

pub struct EditorState {
    pub edit_kind: EditKind,
    pub save_on_success: SaveOnSuccess,
    pub vim: ViEditor,
    pub markdown_highlighter: RefCell<MarkdownHighlighter>,
    pub tag_completion: EditorTagCompletionState,
}

#[derive(Debug, Clone, Default)]
pub struct EditorTagCompletionState {
    selected: usize,
}

impl EditorTagCompletionState {
    pub fn reset(&mut self) {
        self.selected = 0;
    }

    pub fn selected(&self, len: usize) -> usize {
        if len == 0 {
            0
        } else {
            self.selected.min(len.saturating_sub(1))
        }
    }

    pub fn select_next(&mut self, len: usize) {
        if len == 0 {
            self.selected = 0;
            return;
        }
        self.selected = (self.selected(len).saturating_add(1)) % len;
    }

    pub fn select_prev(&mut self, len: usize) {
        if len == 0 {
            self.selected = 0;
            return;
        }
        let current = self.selected(len);
        self.selected = if current == 0 { len - 1 } else { current - 1 };
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            global: GlobalState {
                screen: Screen::Login,
                should_quit: false,
                overlays: OverlayStack::default(),
                status: "未登录".to_string(),
                me: None,
            },
            login: LoginState {
                username: String::new(),
                password: String::new(),
                focus: 0,
            },
            register: RegisterState {
                username: String::new(),
                password: String::new(),
                nickname: String::new(),
                focus: 0,
            },
            main: MainState {
                focus: Focus::Memos,
                sidebar_visible: true,
                stats: None,
                tag_meta: None,
                selected_tag: String::new(),
                memos: Vec::new(),
                selected_memo_row: None,
                memo_cache: HashMap::new(),
                memo: None,
                pending_open_overlay_preview: None,
                pending_open_overlay_preview_after_page_load: None,
                memo_ids_all: Vec::new(),
                memos_loaded: 0,
                pending_g_at: None,
            },
            editor: EditorState {
                edit_kind: EditKind::Create,
                save_on_success: SaveOnSuccess::Stay,
                vim: ViEditor::default(),
                markdown_highlighter: RefCell::new(SourceHighlightHook::new(
                    ratatui_md::render_source,
                )),
                tag_completion: EditorTagCompletionState::default(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui_vi::StylePatch;

    use super::*;

    #[test]
    fn markdown_highlighter_emits_styled_spans() {
        let vim = ViEditor::from_text("# Title\nsee `code` and [link](https://x)\n");
        let rev = vim.buffer().revision();
        let expected_lines = vim.buffer().lines().len();

        let mut highlighter = SourceHighlightHook::new(ratatui_md::render_source);
        highlighter.update_with(rev, expected_lines, || vim.buffer().text());

        let mut spans = Vec::new();
        highlighter.append_line_spans(&mut spans, 1);

        let any_styled = spans.iter().any(|span| span.patch != StylePatch::default());
        assert!(any_styled);
    }

    #[test]
    fn vi_editor_accepts_markdown_format_hook() {
        let _vim = ViEditor::from_text("# Title\n\nx\n").with_format_hook(ratatui_md::format);
    }
}
