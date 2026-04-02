use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::time::Instant;

use crate::model::{Memo, MemoId, TreeMeta, User};
use crate::tui::ratatui_command_palette::PaletteState;
use crate::tui::ratatui_vi::{SourceHighlightHook, ViEditor};
use ratatui::text::Text;

use crate::app::{
    EditKind, EditorPresentation, Focus, PreviewPresentation, Screen, overlay::OverlayStack,
};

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
    pub status: StatusMessage,
    pub command_dock: CommandDockState,
    pub me: Option<User>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
    Info,
    Loading,
    Error,
}

#[derive(Debug, Clone)]
pub struct StatusMessage {
    pub text: String,
    pub tone: StatusTone,
}

impl StatusMessage {
    pub fn new(text: impl Into<String>, tone: StatusTone) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }

    pub fn info(text: impl Into<String>) -> Self {
        Self::new(text, StatusTone::Info)
    }

    pub fn loading(text: impl Into<String>) -> Self {
        Self::new(text, StatusTone::Loading)
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self::new(text, StatusTone::Error)
    }
}

impl Default for StatusMessage {
    fn default() -> Self {
        Self::info("")
    }
}

impl Deref for StatusMessage {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.text.as_str()
    }
}

impl PartialEq<&str> for StatusMessage {
    fn eq(&self, other: &&str) -> bool {
        self.text == *other
    }
}

impl PartialEq<StatusMessage> for &str {
    fn eq(&self, other: &StatusMessage) -> bool {
        *self == other.text
    }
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
    pub tag_meta: Option<TreeMeta>,
    pub selected_tag: String,
    pub memo_search: MemoSearchState,
    pub memos: Vec<MemoListEntry>,
    pub selected_memo_row: Option<usize>,
    pub memo_cache: HashMap<MemoId, Memo>,
    pub memo: Option<Memo>,
    pub preview: PreviewState,
    pub pending_open_overlay_preview: Option<MemoId>,
    pub pending_open_overlay_preview_after_page_load: Option<MemoId>,
    pub memo_ids_all: Vec<MemoId>,
    pub memo_total_count: usize,
    pub has_more_memos: bool,
    pub next_memo_cursor: Option<String>,
    pub memos_loaded: usize,
    pub pending_g_at: Option<Instant>,
}

pub struct EditorState {
    pub edit_kind: EditKind,
    pub presentation: EditorPresentation,
    pub return_focus: Focus,
    pub restore_preview: Option<PreviewPresentation>,
    pub save_on_success: SaveOnSuccess,
    pub vim: ViEditor,
    pub markdown_highlighter: RefCell<MarkdownHighlighter>,
    pub tag_completion: EditorTagCompletionState,
}

pub struct CommandDockState {
    pub expanded: bool,
    pub palette: PaletteState,
}

impl Default for CommandDockState {
    fn default() -> Self {
        Self {
            expanded: false,
            palette: PaletteState::new(Vec::new()),
        }
    }
}

pub struct PreviewState {
    pub presentation: PreviewPresentation,
    pub scroll: u16,
    pub max_scroll: u16,
    pub pending_load: Option<MemoId>,
    pub pending_open_after_page_load: Option<MemoId>,
}

#[derive(Debug, Clone, Default)]
pub struct MemoSearchState {
    pub editing: bool,
    pub draft: String,
    pub applied: Option<String>,
}

impl Default for PreviewState {
    fn default() -> Self {
        Self {
            presentation: PreviewPresentation::Hidden,
            scroll: 0,
            max_scroll: 0,
            pending_load: None,
            pending_open_after_page_load: None,
        }
    }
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
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            global: GlobalState {
                screen: Screen::Login,
                should_quit: false,
                overlays: OverlayStack::default(),
                status: StatusMessage::default(),
                command_dock: CommandDockState::default(),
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
                focus: Focus::MemoList,
                sidebar_visible: true,
                tag_meta: None,
                selected_tag: String::new(),
                memo_search: MemoSearchState::default(),
                memos: Vec::new(),
                selected_memo_row: None,
                memo_cache: HashMap::new(),
                memo: None,
                preview: PreviewState::default(),
                pending_open_overlay_preview: None,
                pending_open_overlay_preview_after_page_load: None,
                memo_ids_all: Vec::new(),
                memo_total_count: 0,
                has_more_memos: false,
                next_memo_cursor: None,
                memos_loaded: 0,
                pending_g_at: None,
            },
            editor: EditorState {
                edit_kind: EditKind::Create,
                presentation: EditorPresentation::Hidden,
                return_focus: Focus::MemoList,
                restore_preview: None,
                save_on_success: SaveOnSuccess::Stay,
                vim: ViEditor::default(),
                markdown_highlighter: RefCell::new(SourceHighlightHook::new(
                    crate::tui::ratatui_md::render_source,
                )),
                tag_completion: EditorTagCompletionState::default(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tui::ratatui_vi::StylePatch;

    use super::*;

    #[test]
    fn markdown_highlighter_emits_styled_spans() {
        let vim = ViEditor::from_text("# Title\nsee `code` and [link](https://x)\n");
        let rev = vim.buffer().revision();
        let expected_lines = vim.buffer().lines().len();

        let mut highlighter = SourceHighlightHook::new(crate::tui::ratatui_md::render_source);
        highlighter.update_with(rev, expected_lines, || vim.buffer().text());

        let mut spans = Vec::new();
        highlighter.append_line_spans(&mut spans, 1);

        let any_styled = spans.iter().any(|span| span.patch != StylePatch::default());
        assert!(any_styled);
    }

    #[test]
    fn vi_editor_accepts_markdown_format_hook() {
        let _vim =
            ViEditor::from_text("# Title\n\nx\n").with_format_hook(crate::tui::ratatui_md::format);
    }
}
