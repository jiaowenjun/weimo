use crate::app::{App, Overlay};
use crate::config::KeymapConfig;
use crate::tui::ratatui_vi::ViMode;
use crate::ui::components;

use super::context::{HelpContext, help_context};
use super::keys::{dock_keys, labeled_keys};
use super::model::{DockHintRole, InteractionSection};
use super::sections::shared_interaction_sections;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DockSummary {
    pub(crate) current: String,
    pub(crate) exit: Option<String>,
    pub(crate) navigation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SurfaceContext {
    Help,
    Confirm,
    TagPicker { search_active: bool },
    Base(HelpContext),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DockHints {
    pub(super) exit: Option<String>,
    pub(super) navigation: Option<String>,
}

pub(crate) fn command_dock_summary(app: &App) -> DockSummary {
    let surface = surface_context(app);
    let shared_hints = surface_dock_hints(app, surface);

    DockSummary {
        current: current_interface_label(app, surface),
        exit: shared_hints
            .as_ref()
            .and_then(|hints| hints.exit.clone())
            .or_else(|| fallback_exit_hint(app, surface)),
        navigation: shared_hints
            .as_ref()
            .and_then(|hints| hints.navigation.clone())
            .or_else(|| fallback_nav_hint(app, surface)),
    }
}

fn surface_context(app: &App) -> SurfaceContext {
    match app.state.global.overlays.top() {
        Some(Overlay::Help(_)) => SurfaceContext::Help,
        Some(Overlay::Confirm(_)) => SurfaceContext::Confirm,
        Some(Overlay::TagPicker(_)) => SurfaceContext::TagPicker {
            search_active: app.ui.main.tag_state.is_search_active(),
        },
        None => SurfaceContext::Base(help_context(app)),
    }
}

fn surface_dock_hints(app: &App, surface: SurfaceContext) -> Option<DockHints> {
    match surface {
        SurfaceContext::Help | SurfaceContext::Confirm => None,
        SurfaceContext::TagPicker { search_active } => {
            context_dock_hints(HelpContext::TagPicker { search_active }, &app.config.keymap)
        }
        SurfaceContext::Base(context) => context_dock_hints(context, &app.config.keymap),
    }
}

fn context_dock_hints(context: HelpContext, keymap: &KeymapConfig) -> Option<DockHints> {
    let sections = shared_interaction_sections(context, keymap)?;
    Some(dock_hints_from_sections(&sections))
}

pub(super) fn dock_hints_from_sections(sections: &[InteractionSection]) -> DockHints {
    let mut exit: Option<(u8, usize, String)> = None;
    let mut navigation = Vec::new();
    let mut index = 0usize;

    for section in sections {
        for item in &section.items {
            if let Some(hint) = item.dock_hint {
                let text = format!("{} {}", dock_keys(&item.keys), hint.desc);
                match hint.role {
                    DockHintRole::Exit => {
                        let candidate = (hint.order, index, text);
                        if exit.as_ref().is_none_or(|current| {
                            (candidate.0, candidate.1) < (current.0, current.1)
                        }) {
                            exit = Some(candidate);
                        }
                    }
                    DockHintRole::Navigation => navigation.push((hint.order, index, text)),
                }
                index += 1;
            }
        }
    }

    navigation.sort_by_key(|(order, item_index, _)| (*order, *item_index));

    DockHints {
        exit: exit.map(|(_, _, text)| text),
        navigation: if navigation.is_empty() {
            None
        } else {
            Some(
                navigation
                    .into_iter()
                    .map(|(_, _, text)| text)
                    .collect::<Vec<_>>()
                    .join("  "),
            )
        },
    }
}

fn current_interface_label(app: &App, surface: SurfaceContext) -> String {
    match surface {
        SurfaceContext::Help => "帮助".to_string(),
        SurfaceContext::Confirm => "确认".to_string(),
        SurfaceContext::TagPicker {
            search_active: true,
        } => "标签搜索".to_string(),
        SurfaceContext::TagPicker {
            search_active: false,
        } => "标签选择".to_string(),
        SurfaceContext::Base(context) => match context {
            HelpContext::Login => "登录".to_string(),
            HelpContext::Register => "注册".to_string(),
            HelpContext::MainTags {
                search_active: true,
            } => "标签搜索".to_string(),
            HelpContext::MainTags {
                search_active: false,
            } => "标签".to_string(),
            HelpContext::MainMemos {
                search_editing: true,
                ..
            } => memo_search_label(app.state.main.memo_search.draft.as_str()),
            HelpContext::MainMemos { .. } => "笔记".to_string(),
            HelpContext::TagPicker {
                search_active: true,
            } => "标签搜索".to_string(),
            HelpContext::TagPicker {
                search_active: false,
            } => "标签选择".to_string(),
            HelpContext::MemoPreview => "预览".to_string(),
            HelpContext::Editor { .. } => editor_dock_label(app),
        },
    }
}

fn memo_search_label(query: &str) -> String {
    if query.is_empty() {
        "笔记搜索 /".to_string()
    } else {
        format!("笔记搜索 / {}", query)
    }
}

fn editor_dock_label(app: &App) -> String {
    format!(
        "编辑器 · {}",
        components::editor::status_bar_left_text(&app.state.editor.vim)
    )
}

fn fallback_exit_hint(app: &App, surface: SurfaceContext) -> Option<String> {
    match surface {
        SurfaceContext::Help => Some(format!(
            "{} 关闭",
            app.config.keymap.overlay.help.close.display()
        )),
        SurfaceContext::Confirm => Some(format!(
            "{} 取消",
            app.config.keymap.overlay.confirm.no.display()
        )),
        SurfaceContext::TagPicker { .. } => Some("Esc 关闭".to_string()),
        SurfaceContext::Base(context) => match context {
            HelpContext::Login => Some(format!(
                "{} 退出",
                app.config.keymap.screen.login.quit.display()
            )),
            HelpContext::Register => Some(format!(
                "{} 返回",
                app.config.keymap.screen.register.back_to_login.display()
            )),
            HelpContext::Editor { mode, .. } => Some(editor_exit_hint(app, mode)),
            HelpContext::MemoPreview => Some(format!(
                "{} 返回",
                app.config.keymap.overlay.memo_preview.close.display()
            )),
            HelpContext::MainTags { .. } => Some(format!(
                "{} 返回",
                app.config.keymap.screen.main.focus_memos.display()
            )),
            HelpContext::MainMemos {
                search_editing: true,
                ..
            } => Some("Esc 取消".to_string()),
            HelpContext::MainMemos {
                search_applied: true,
                ..
            } => Some("Esc 清除".to_string()),
            HelpContext::MainMemos { .. } => Some(format!(
                "{} 退出",
                app.config.keymap.screen.main.quit.display()
            )),
            HelpContext::TagPicker { .. } => Some("Esc 关闭".to_string()),
        },
    }
}

fn editor_exit_hint(app: &App, mode: ViMode) -> String {
    match mode {
        ViMode::Normal => format!(
            "{} 退出",
            app.config.keymap.screen.editor.exit_editor_normal.display()
        ),
        ViMode::Insert => "Esc 退出插入".to_string(),
        ViMode::Cmdline => "Esc 退出命令模式".to_string(),
        ViMode::VisualLine | ViMode::VisualChar => "Esc 退出可视".to_string(),
    }
}

fn fallback_nav_hint(app: &App, surface: SurfaceContext) -> Option<String> {
    match surface {
        SurfaceContext::Help => labeled_keys(
            [
                Some(app.config.keymap.overlay.help.scroll_down.display()),
                Some(app.config.keymap.overlay.help.scroll_up.display()),
            ],
            "上下滚动",
        ),
        SurfaceContext::Confirm => Some(format!(
            "{} 确认",
            app.config.keymap.overlay.confirm.yes.display()
        )),
        SurfaceContext::TagPicker { .. } => {
            labeled_keys([Some("j".to_string()), Some("k".to_string())], "上下移动")
        }
        SurfaceContext::Base(context) => match context {
            HelpContext::Login | HelpContext::Register => Some("Tab 切换焦点".to_string()),
            HelpContext::Editor { mode, .. } => match mode {
                ViMode::Normal => labeled_keys(
                    [
                        Some("h".to_string()),
                        Some("j".to_string()),
                        Some("k".to_string()),
                        Some("l".to_string()),
                    ],
                    "移动光标",
                ),
                ViMode::VisualLine | ViMode::VisualChar => labeled_keys(
                    [
                        Some("h".to_string()),
                        Some("j".to_string()),
                        Some("k".to_string()),
                        Some("l".to_string()),
                    ],
                    "调整选区",
                ),
                ViMode::Insert | ViMode::Cmdline => None,
            },
            HelpContext::MemoPreview => labeled_keys(
                [
                    Some(app.config.keymap.overlay.memo_preview.prev_memo.display()),
                    Some(app.config.keymap.overlay.memo_preview.next_memo.display()),
                ],
                "切换笔记",
            ),
            HelpContext::MainTags { .. } => {
                labeled_keys([Some("j".to_string()), Some("k".to_string())], "上下移动")
            }
            HelpContext::MainMemos {
                search_editing: true,
                ..
            } => Some("Enter 应用".to_string()),
            HelpContext::MainMemos {
                search_applied: true,
                ..
            } => {
                let memo_nav = labeled_keys(
                    [
                        Some(app.config.keymap.main.memos.down.display()),
                        Some(app.config.keymap.main.memos.up.display()),
                    ],
                    "上下移动",
                );
                match memo_nav {
                    Some(nav) => Some(format!("/ 修改  {}", nav)),
                    None => Some("/ 修改".to_string()),
                }
            }
            HelpContext::MainMemos { .. } => labeled_keys(
                [
                    Some(app.config.keymap.main.memos.down.display()),
                    Some(app.config.keymap.main.memos.up.display()),
                ],
                "上下移动",
            ),
            HelpContext::TagPicker { .. } => {
                labeled_keys([Some("j".to_string()), Some("k".to_string())], "上下移动")
            }
        },
    }
}
