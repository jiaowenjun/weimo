use crate::app::{App, Focus, Overlay, Screen};
use crate::config::KeymapConfig;
use crate::domain::tag_completion;
use crate::tui::ratatui_vi::ViMode;

use super::components;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DockSummary {
    pub(crate) current: String,
    pub(crate) exit: Option<String>,
    pub(crate) navigation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InteractionSection {
    pub(crate) title: &'static str,
    pub(crate) items: Vec<InteractionItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InteractionItem {
    pub(crate) keys: String,
    pub(crate) help_desc: Option<&'static str>,
    dock_hint: Option<DockHint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SurfaceContext {
    Help,
    Confirm,
    TagPicker { search_active: bool },
    Base(HelpContext),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DockHintRole {
    Exit,
    Navigation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DockHint {
    role: DockHintRole,
    desc: &'static str,
    order: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DockHints {
    exit: Option<String>,
    navigation: Option<String>,
}

impl InteractionItem {
    fn new(keys: impl Into<String>, help_desc: &'static str) -> Self {
        Self {
            keys: keys.into(),
            help_desc: Some(help_desc),
            dock_hint: None,
        }
    }

    fn dock_only(
        keys: impl Into<String>,
        role: DockHintRole,
        dock_desc: &'static str,
        order: u8,
    ) -> Self {
        Self {
            keys: keys.into(),
            help_desc: None,
            dock_hint: Some(DockHint {
                role,
                desc: dock_desc,
                order,
            }),
        }
    }

    fn with_dock_hint(mut self, role: DockHintRole, dock_desc: &'static str, order: u8) -> Self {
        self.dock_hint = Some(DockHint {
            role,
            desc: dock_desc,
            order,
        });
        self
    }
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

pub(crate) fn shared_interaction_sections(
    context: HelpContext,
    keymap: &KeymapConfig,
) -> Option<Vec<InteractionSection>> {
    match context {
        HelpContext::MainTags {
            search_active: false,
        } => Some(vec![main_tags_actions_section(keymap), tag_tree_section()]),
        HelpContext::MainTags {
            search_active: true,
        } => Some(vec![main_tag_search_section(keymap)]),
        HelpContext::MainMemos {
            search_editing: true,
            ..
        } => Some(vec![memo_search_section(true)]),
        HelpContext::MainMemos {
            sidebar_visible,
            search_applied: true,
            ..
        } => Some(vec![
            main_memos_actions_section(keymap, sidebar_visible),
            memo_list_section(keymap, sidebar_visible),
            memo_search_section(false),
        ]),
        HelpContext::MainMemos {
            sidebar_visible,
            search_editing: false,
            search_applied: false,
        } => Some(vec![
            main_memos_actions_section(keymap, sidebar_visible),
            memo_list_section(keymap, sidebar_visible),
        ]),
        HelpContext::TagPicker {
            search_active: false,
        } => Some(vec![tag_picker_section()]),
        HelpContext::TagPicker {
            search_active: true,
        } => Some(vec![tag_picker_search_section()]),
        HelpContext::MemoPreview => Some(vec![
            memo_preview_actions_section(keymap),
            memo_preview_navigation_section(keymap),
        ]),
        HelpContext::Login | HelpContext::Register | HelpContext::Editor { .. } => None,
    }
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

fn dock_hints_from_sections(sections: &[InteractionSection]) -> DockHints {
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

fn main_tags_actions_section(keymap: &KeymapConfig) -> InteractionSection {
    let mut items = vec![
        InteractionItem::new(keymap.screen.main.refresh.display(), "刷新标签与笔记"),
        InteractionItem::new(
            combine_help_keys([
                Some(keymap.screen.main.new_memo.display()),
                Some(keymap.screen.main.edit_memo.display()),
                Some(keymap.screen.main.delete_memo.display()),
            ]),
            "新建 / 编辑 / 删除笔记",
        ),
        InteractionItem::new(
            keymap.screen.main.toggle_sidebar.display(),
            "显示 / 隐藏侧栏",
        ),
        InteractionItem::new(keymap.screen.main.logout.display(), "退出登录"),
    ];

    let focus_memos = keymap.screen.main.focus_memos.display();
    if !focus_memos.is_empty() {
        items.insert(
            0,
            InteractionItem::new(focus_memos, "切到笔记列表").with_dock_hint(
                DockHintRole::Exit,
                "返回",
                0,
            ),
        );
    }

    InteractionSection {
        title: "主界面操作",
        items,
    }
}

fn main_tag_search_section(keymap: &KeymapConfig) -> InteractionSection {
    let mut items = Vec::new();
    let focus_memos = keymap.screen.main.focus_memos.display();
    if !focus_memos.is_empty() {
        items.push(InteractionItem::dock_only(
            focus_memos,
            DockHintRole::Exit,
            "返回",
            0,
        ));
    }
    items.extend(tag_search_items(None));

    InteractionSection {
        title: "标签搜索",
        items,
    }
}

fn main_memos_actions_section(keymap: &KeymapConfig, sidebar_visible: bool) -> InteractionSection {
    let focus_keys = keymap.screen.main.select_tag.display();
    let focus_desc = if sidebar_visible {
        "切到标签树"
    } else {
        "打开标签选择"
    };

    InteractionSection {
        title: "主界面操作",
        items: vec![
            InteractionItem::dock_only(
                keymap.screen.main.quit.display(),
                DockHintRole::Exit,
                "退出",
                1,
            ),
            InteractionItem::new(focus_keys, focus_desc),
            InteractionItem::new(keymap.screen.main.refresh.display(), "刷新标签与笔记"),
            InteractionItem::new(
                combine_help_keys([
                    Some(keymap.screen.main.new_memo.display()),
                    Some(keymap.screen.main.edit_memo.display()),
                    Some(keymap.screen.main.delete_memo.display()),
                ]),
                "新建 / 编辑 / 删除笔记",
            ),
            InteractionItem::new(
                keymap.screen.main.toggle_sidebar.display(),
                "显示 / 隐藏侧栏",
            ),
            InteractionItem::new(keymap.screen.main.logout.display(), "退出登录"),
        ],
    }
}

fn tag_tree_section() -> InteractionSection {
    InteractionSection {
        title: "标签树",
        items: vec![
            InteractionItem::new("j / k", "上下移动").with_dock_hint(
                DockHintRole::Navigation,
                "上下移动",
                1,
            ),
            InteractionItem::new("J / K", "切换同级"),
            InteractionItem::new("← / → / h / l / Space", "折叠 / 展开 / 父子切换"),
            InteractionItem::new("Enter", "切换标签并聚焦笔记"),
            InteractionItem::new("/", "搜索标签"),
        ],
    }
}

fn tag_picker_search_section() -> InteractionSection {
    InteractionSection {
        title: "标签搜索",
        items: tag_search_items(Some("关闭")),
    }
}

fn tag_search_items(exit_dock_desc: Option<&'static str>) -> Vec<InteractionItem> {
    let mut items = vec![
        InteractionItem::new("输入 / Backspace", "输入搜索条件"),
        InteractionItem::new("j / k", "上下移动").with_dock_hint(
            DockHintRole::Navigation,
            "上下移动",
            1,
        ),
        InteractionItem::new("Enter", "选择标签"),
    ];

    let esc = InteractionItem::new("Esc", "取消搜索");
    items.push(match exit_dock_desc {
        Some(desc) => esc.with_dock_hint(DockHintRole::Exit, desc, 0),
        None => esc,
    });
    items
}

fn memo_list_section(keymap: &KeymapConfig, sidebar_visible: bool) -> InteractionSection {
    let mut items = vec![
        InteractionItem::new(
            combine_help_keys([
                Some(keymap.main.memos.down.display()),
                Some(keymap.main.memos.up.display()),
            ]),
            "上下移动",
        )
        .with_dock_hint(DockHintRole::Navigation, "上下移动", 1),
        InteractionItem::new(
            combine_help_keys([
                Some(keymap.main.memos.page_up.display()),
                Some(keymap.main.memos.page_down.display()),
            ]),
            "整页翻动",
        ),
        InteractionItem::new(
            combine_help_keys([
                Some(keymap.main.memos.jump_top.display()),
                Some(keymap.main.memos.jump_bottom.display()),
            ]),
            "跳到顶部 / 底部",
        ),
        InteractionItem::new("/", "搜索笔记"),
        InteractionItem::new(keymap.main.memos.open_preview.display(), "打开预览"),
    ];
    if sidebar_visible && !keymap.main.memos.focus_tags.is_empty() {
        items.push(InteractionItem::new(
            keymap.main.memos.focus_tags.display(),
            "返回标签树",
        ));
    }

    InteractionSection {
        title: "笔记列表",
        items,
    }
}

fn memo_search_section(editing: bool) -> InteractionSection {
    let items = if editing {
        vec![
            InteractionItem::new("输入 / Backspace", "输入搜索条件"),
            InteractionItem::new("Enter", "应用搜索").with_dock_hint(
                DockHintRole::Navigation,
                "应用",
                0,
            ),
            InteractionItem::new("Esc", "取消搜索").with_dock_hint(DockHintRole::Exit, "取消", 0),
        ]
    } else {
        vec![
            InteractionItem::new("/", "修改搜索条件").with_dock_hint(
                DockHintRole::Navigation,
                "修改",
                0,
            ),
            InteractionItem::new("Esc", "清除搜索").with_dock_hint(DockHintRole::Exit, "清除", 0),
            InteractionItem::new("Space", "打开当前笔记预览"),
        ]
    };

    let title = if editing {
        "笔记搜索"
    } else {
        "笔记搜索"
    };
    InteractionSection { title, items }
}

fn tag_picker_section() -> InteractionSection {
    InteractionSection {
        title: "标签选择",
        items: vec![
            InteractionItem::new("j / k", "上下移动").with_dock_hint(
                DockHintRole::Navigation,
                "上下移动",
                1,
            ),
            InteractionItem::new("J / K", "切换同级"),
            InteractionItem::new("← / → / h / l / Space", "折叠 / 展开 / 父子切换"),
            InteractionItem::new("Enter", "选择标签"),
            InteractionItem::new("/", "搜索标签"),
            InteractionItem::new("Esc", "关闭选择").with_dock_hint(DockHintRole::Exit, "关闭", 0),
        ],
    }
}

fn memo_preview_actions_section(keymap: &KeymapConfig) -> InteractionSection {
    InteractionSection {
        title: "预览操作",
        items: vec![
            InteractionItem::new(
                keymap.overlay.memo_preview.close.display(),
                "关闭预览 / 返回列表",
            )
            .with_dock_hint(DockHintRole::Exit, "返回", 0),
            InteractionItem::new(
                keymap.overlay.memo_preview.fullscreen.display(),
                "全屏 / 退出全屏",
            ),
            InteractionItem::new(
                combine_help_keys([
                    Some(keymap.overlay.memo_preview.new_memo.display()),
                    Some(keymap.overlay.memo_preview.edit_memo.display()),
                    Some(keymap.overlay.memo_preview.delete_memo.display()),
                ]),
                "新建 / 编辑 / 删除笔记",
            ),
            InteractionItem::new(keymap.overlay.memo_preview.refresh.display(), "刷新数据"),
            InteractionItem::new(keymap.overlay.memo_preview.logout.display(), "退出登录"),
        ],
    }
}

fn memo_preview_navigation_section(keymap: &KeymapConfig) -> InteractionSection {
    InteractionSection {
        title: "预览浏览",
        items: vec![
            InteractionItem::new(
                combine_help_keys([
                    Some(keymap.overlay.memo_preview.prev_memo.display()),
                    Some(keymap.overlay.memo_preview.next_memo.display()),
                ]),
                "上一篇 / 下一篇",
            )
            .with_dock_hint(DockHintRole::Navigation, "切换笔记", 0),
            InteractionItem::new(
                combine_help_keys([
                    Some(keymap.overlay.memo_preview.scroll_up.display()),
                    Some(keymap.overlay.memo_preview.scroll_down.display()),
                ]),
                "上下滚动",
            ),
            InteractionItem::new(
                combine_help_keys([
                    Some(keymap.overlay.memo_preview.page_up.display()),
                    Some(keymap.overlay.memo_preview.page_down.display()),
                ]),
                "整页翻动",
            ),
            InteractionItem::new(
                combine_help_keys([
                    Some(keymap.overlay.memo_preview.scroll_top.display()),
                    Some(keymap.overlay.memo_preview.scroll_bottom.display()),
                ]),
                "当前笔记顶 / 底",
            ),
            InteractionItem::new(
                combine_help_keys([
                    Some(keymap.overlay.memo_preview.jump_top.display()),
                    Some(keymap.overlay.memo_preview.jump_last_loaded.display()),
                ]),
                "已加载首篇 / 末篇",
            ),
        ],
    }
}

fn labeled_keys<const N: usize>(keys: [Option<String>; N], label: &str) -> Option<String> {
    let keys = combine_keys(keys);
    if keys.is_empty() {
        None
    } else {
        Some(format!("{} {}", keys, label))
    }
}

fn combine_help_keys<const N: usize>(keys: [Option<String>; N]) -> String {
    join_keys(keys, " / ")
}

fn combine_keys<const N: usize>(keys: [Option<String>; N]) -> String {
    join_keys(keys, "/")
}

fn join_keys<const N: usize>(keys: [Option<String>; N], separator: &str) -> String {
    let mut unique = Vec::new();
    for key in keys.into_iter().flatten() {
        let key = key.trim().to_string();
        if !key.is_empty() && !unique.contains(&key) {
            unique.push(key);
        }
    }
    unique.join(separator)
}

fn dock_keys(keys: &str) -> String {
    keys.replace(" / ", "/")
}

#[cfg(test)]
mod tests {
    use super::{HelpContext, dock_hints_from_sections, shared_interaction_sections};
    use crate::config::AppConfig;

    #[test]
    fn main_tag_search_keeps_help_focused_but_retains_back_hint_for_dock() {
        let cfg = AppConfig::default();
        let sections = shared_interaction_sections(
            HelpContext::MainTags {
                search_active: true,
            },
            &cfg.keymap,
        )
        .expect("missing main tag search sections");

        assert_eq!(sections.len(), 1);
        assert!(
            sections[0]
                .items
                .iter()
                .any(|item| item.help_desc.is_none())
        );

        let dock = dock_hints_from_sections(&sections);
        assert_eq!(dock.exit.as_deref(), Some("Esc 返回"));
        assert_eq!(dock.navigation.as_deref(), Some("j/k 上下移动"));
    }

    #[test]
    fn applied_memo_search_prioritizes_search_hint_before_list_navigation() {
        let cfg = AppConfig::default();
        let sections = shared_interaction_sections(
            HelpContext::MainMemos {
                sidebar_visible: true,
                search_editing: false,
                search_applied: true,
            },
            &cfg.keymap,
        )
        .expect("missing applied memo search sections");

        let dock = dock_hints_from_sections(&sections);
        assert_eq!(dock.exit.as_deref(), Some("Esc 清除"));
        assert_eq!(dock.navigation.as_deref(), Some("/ 修改  j/k 上下移动"));
    }
}
