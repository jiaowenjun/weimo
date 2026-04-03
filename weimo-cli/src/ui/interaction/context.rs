use crate::app::{App, Focus, Overlay, Screen};
use crate::domain::tag_completion;
use crate::tui::ratatui_vi::ViMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HelpContext {
    Login,
    Register,
    MainTags {
        search_active: bool,
    },
    MainMemos {
        sidebar_visible: bool,
        search_editing: bool,
        search_applied: bool,
    },
    TagPicker {
        search_active: bool,
    },
    MemoPreview,
    Editor {
        mode: ViMode,
        tag_completion_active: bool,
    },
}

pub(crate) fn help_context(app: &App) -> HelpContext {
    let overlays = &app.state.global.overlays;
    let top_non_help = overlays.top_non_help();

    match top_non_help {
        Some(Overlay::TagPicker(_)) => HelpContext::TagPicker {
            search_active: app.ui.main.tag_state.is_search_active(),
        },
        _ => match app.state.global.screen {
            Screen::Login => HelpContext::Login,
            Screen::Register => HelpContext::Register,
            Screen::Workspace => {
                if app.editor_visible() {
                    HelpContext::Editor {
                        mode: app.state.editor.vim.mode(),
                        tag_completion_active: editor_tag_completion_active(app),
                    }
                } else if app.preview_focus_active() {
                    HelpContext::MemoPreview
                } else {
                    let sidebar_visible =
                        app.state.main.sidebar_visible && app.layout.main.sidebar_allowed_by_width;
                    if app.state.main.focus == Focus::Sidebar && sidebar_visible {
                        HelpContext::MainTags {
                            search_active: app.ui.main.tag_state.is_search_active(),
                        }
                    } else {
                        HelpContext::MainMemos {
                            sidebar_visible,
                            search_editing: app.state.main.memo_search.editing,
                            search_applied: app.state.main.memo_search.applied.is_some(),
                        }
                    }
                }
            }
        },
    }
}

pub(crate) fn help_context_label(context: HelpContext) -> &'static str {
    match context {
        HelpContext::Login => "登录",
        HelpContext::Register => "注册",
        HelpContext::MainTags {
            search_active: false,
        } => "主界面·标签",
        HelpContext::MainTags {
            search_active: true,
        } => "主界面·标签搜索",
        HelpContext::MainMemos {
            search_editing: true,
            ..
        } => "主界面·笔记搜索",
        HelpContext::MainMemos { .. } => "主界面·笔记",
        HelpContext::TagPicker {
            search_active: false,
        } => "标签选择",
        HelpContext::TagPicker {
            search_active: true,
        } => "标签选择·搜索",
        HelpContext::MemoPreview => "笔记预览",
        HelpContext::Editor { mode, .. } => match mode {
            ViMode::Normal => "编辑器·普通模式",
            ViMode::Insert => "编辑器·插入模式",
            ViMode::Cmdline => "编辑器·命令模式",
            ViMode::VisualLine | ViMode::VisualChar => "编辑器·可视模式",
        },
    }
}

fn editor_tag_completion_active(app: &App) -> bool {
    if app.state.editor.vim.mode() != ViMode::Insert {
        return false;
    }

    app.state.main.tag_meta.as_ref().is_some_and(|meta| {
        tag_completion::session_for_cursor(
            meta,
            app.state.editor.vim.buffer().lines(),
            app.state.editor.vim.buffer().cursor_pos_bytes(),
        )
        .is_some()
    })
}
