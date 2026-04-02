use crate::config::KeymapConfig;
use crate::ui::vm::HelpContext;

use super::model::{HelpItem, HelpSection};

pub(super) fn help_sections(context: HelpContext, keymap: &KeymapConfig) -> Vec<HelpSection> {
    let mut sections = vec![global_help_section(context, keymap)];

    match context {
        HelpContext::Login => sections.push(login_help_section(keymap)),
        HelpContext::Register => sections.push(register_help_section(keymap)),
        HelpContext::MainTags {
            search_active: false,
        } => sections.extend([main_tags_actions_section(keymap), tag_tree_help_section()]),
        HelpContext::MainTags {
            search_active: true,
        } => sections.push(tag_search_help_section()),
        HelpContext::MainMemos {
            search_editing: true,
            ..
        } => sections.push(memo_search_help_section(true)),
        HelpContext::MainMemos {
            sidebar_visible,
            search_applied: true,
            ..
        } => sections.extend([
            main_memos_actions_section(keymap, sidebar_visible),
            memo_list_help_section(keymap, sidebar_visible),
            memo_search_help_section(false),
        ]),
        HelpContext::MainMemos {
            sidebar_visible,
            search_editing: false,
            search_applied: false,
        } => sections.extend([
            main_memos_actions_section(keymap, sidebar_visible),
            memo_list_help_section(keymap, sidebar_visible),
        ]),
        HelpContext::TagPicker {
            search_active: false,
        } => sections.push(tag_picker_help_section()),
        HelpContext::TagPicker {
            search_active: true,
        } => sections.push(tag_search_help_section()),
        HelpContext::MemoPreview => sections.extend([
            memo_preview_actions_section(keymap),
            memo_preview_navigation_section(keymap),
        ]),
        HelpContext::Editor {
            mode,
            tag_completion_active,
        } => {
            sections.push(editor_command_help_section());
            sections.push(editor_mode_help_section(mode));
            if tag_completion_active {
                sections.push(editor_tag_completion_section());
            }
        }
    }

    sections
        .into_iter()
        .filter(|section| !section.items.is_empty())
        .collect()
}

pub(super) fn help_context_label(context: HelpContext) -> &'static str {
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
            crate::tui::ratatui_vi::ViMode::Normal => "编辑器·普通模式",
            crate::tui::ratatui_vi::ViMode::Insert => "编辑器·插入模式",
            crate::tui::ratatui_vi::ViMode::Cmdline => "编辑器·命令模式",
            crate::tui::ratatui_vi::ViMode::VisualLine
            | crate::tui::ratatui_vi::ViMode::VisualChar => "编辑器·可视模式",
        },
    }
}

fn global_help_section(context: HelpContext, keymap: &KeymapConfig) -> HelpSection {
    let local_quit = match context {
        HelpContext::Login => Some(keymap.screen.login.quit.display()),
        HelpContext::MainTags { .. } | HelpContext::MainMemos { .. } => {
            Some(keymap.screen.main.quit.display())
        }
        _ => None,
    };
    HelpSection {
        title: "通用",
        items: vec![
            HelpItem::new(
                combine_key_displays([Some(keymap.global.quit.display()), local_quit].into_iter()),
                "退出程序",
            ),
            HelpItem::new(
                keymap.global.focus_command_dock.display(),
                "聚焦 / 展开命令栏",
            ),
            HelpItem::new(keymap.global.toggle_help.display(), "打开 / 关闭帮助"),
        ],
    }
}

fn login_help_section(keymap: &KeymapConfig) -> HelpSection {
    HelpSection {
        title: "登录",
        items: vec![
            HelpItem::new(keymap.screen.login.submit.display(), "登录"),
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.screen.login.focus_next.display()),
                        Some(keymap.screen.login.focus_prev.display()),
                    ]
                    .into_iter(),
                ),
                "切换输入框",
            ),
            HelpItem::new(keymap.screen.login.go_register.display(), "进入注册"),
            HelpItem::new(keymap.screen.login.clear_inputs.display(), "清空输入"),
            HelpItem::new(
                keymap.screen.login.clear_session.display(),
                "清除本地登录信息",
            ),
            HelpItem::new("输入", "直接键入字符 | Backspace 删除"),
        ],
    }
}

fn register_help_section(keymap: &KeymapConfig) -> HelpSection {
    HelpSection {
        title: "注册",
        items: vec![
            HelpItem::new(keymap.screen.register.submit.display(), "注册"),
            HelpItem::new(keymap.screen.register.back_to_login.display(), "返回登录"),
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.screen.register.focus_next.display()),
                        Some(keymap.screen.register.focus_prev.display()),
                    ]
                    .into_iter(),
                ),
                "切换输入框",
            ),
            HelpItem::new("输入", "直接键入字符 | Backspace 删除"),
        ],
    }
}

fn main_tags_actions_section(keymap: &KeymapConfig) -> HelpSection {
    let mut items = vec![
        HelpItem::new(keymap.screen.main.refresh.display(), "刷新标签与笔记"),
        HelpItem::new(
            combine_key_displays(
                [
                    Some(keymap.screen.main.new_memo.display()),
                    Some(keymap.screen.main.edit_memo.display()),
                    Some(keymap.screen.main.delete_memo.display()),
                ]
                .into_iter(),
            ),
            "新建 / 编辑 / 删除笔记",
        ),
        HelpItem::new(
            keymap.screen.main.toggle_sidebar.display(),
            "显示 / 隐藏侧栏",
        ),
        HelpItem::new(keymap.screen.main.logout.display(), "退出登录"),
    ];

    if !keymap.screen.main.focus_memos.is_empty() {
        items.insert(
            0,
            HelpItem::new(keymap.screen.main.focus_memos.display(), "切到笔记列表"),
        );
    }

    HelpSection {
        title: "主界面操作",
        items,
    }
}

fn main_memos_actions_section(keymap: &KeymapConfig, sidebar_visible: bool) -> HelpSection {
    let focus_keys = keymap.screen.main.select_tag.display();
    let focus_desc = if sidebar_visible {
        "切到标签树"
    } else {
        "打开标签选择"
    };

    HelpSection {
        title: "主界面操作",
        items: vec![
            HelpItem::new(focus_keys, focus_desc),
            HelpItem::new(keymap.screen.main.refresh.display(), "刷新标签与笔记"),
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.screen.main.new_memo.display()),
                        Some(keymap.screen.main.edit_memo.display()),
                        Some(keymap.screen.main.delete_memo.display()),
                    ]
                    .into_iter(),
                ),
                "新建 / 编辑 / 删除笔记",
            ),
            HelpItem::new(
                keymap.screen.main.toggle_sidebar.display(),
                "显示 / 隐藏侧栏",
            ),
            HelpItem::new(keymap.screen.main.logout.display(), "退出登录"),
        ],
    }
}

fn tag_tree_help_section() -> HelpSection {
    HelpSection {
        title: "标签树",
        items: vec![
            HelpItem::new("j / k", "上下移动"),
            HelpItem::new("J / K", "切换同级"),
            HelpItem::new("← / → / h / l / Space", "折叠 / 展开 / 父子切换"),
            HelpItem::new("Enter", "切换标签并聚焦笔记"),
            HelpItem::new("/", "搜索标签"),
        ],
    }
}

fn tag_search_help_section() -> HelpSection {
    HelpSection {
        title: "标签搜索",
        items: vec![
            HelpItem::new("输入 / Backspace", "输入搜索条件"),
            HelpItem::new("j / k", "上下移动"),
            HelpItem::new("Enter", "选择标签"),
            HelpItem::new("Esc", "取消搜索"),
        ],
    }
}

fn memo_list_help_section(keymap: &KeymapConfig, sidebar_visible: bool) -> HelpSection {
    let mut items = vec![
        HelpItem::new(
            combine_key_displays(
                [
                    Some(keymap.main.memos.up.display()),
                    Some(keymap.main.memos.down.display()),
                ]
                .into_iter(),
            ),
            "上下移动",
        ),
        HelpItem::new(
            combine_key_displays(
                [
                    Some(keymap.main.memos.page_up.display()),
                    Some(keymap.main.memos.page_down.display()),
                ]
                .into_iter(),
            ),
            "整页翻动",
        ),
        HelpItem::new(
            combine_key_displays(
                [
                    Some(keymap.main.memos.jump_top.display()),
                    Some(keymap.main.memos.jump_bottom.display()),
                ]
                .into_iter(),
            ),
            "跳到顶部 / 底部",
        ),
        HelpItem::new("/", "搜索笔记"),
        HelpItem::new(keymap.main.memos.open_preview.display(), "打开预览"),
    ];
    if sidebar_visible && !keymap.main.memos.focus_tags.is_empty() {
        items.push(HelpItem::new(
            keymap.main.memos.focus_tags.display(),
            "返回标签树",
        ));
    }

    HelpSection {
        title: "笔记列表",
        items,
    }
}

fn memo_search_help_section(editing: bool) -> HelpSection {
    let items = if editing {
        vec![
            HelpItem::new("输入 / Backspace", "输入搜索条件"),
            HelpItem::new("Enter", "应用搜索"),
            HelpItem::new("Esc", "取消搜索"),
        ]
    } else {
        vec![
            HelpItem::new("/", "修改搜索条件"),
            HelpItem::new("Esc", "清除搜索"),
            HelpItem::new("Space", "打开当前笔记预览"),
        ]
    };

    HelpSection {
        title: "笔记搜索",
        items,
    }
}

fn tag_picker_help_section() -> HelpSection {
    HelpSection {
        title: "标签选择",
        items: vec![
            HelpItem::new("j / k", "上下移动"),
            HelpItem::new("J / K", "切换同级"),
            HelpItem::new("← / → / h / l / Space", "折叠 / 展开 / 父子切换"),
            HelpItem::new("Enter", "选择标签"),
            HelpItem::new("/", "搜索标签"),
            HelpItem::new("Esc", "关闭选择"),
        ],
    }
}

fn memo_preview_actions_section(keymap: &KeymapConfig) -> HelpSection {
    HelpSection {
        title: "预览操作",
        items: vec![
            HelpItem::new(
                keymap.overlay.memo_preview.close.display(),
                "关闭预览 / 返回列表",
            ),
            HelpItem::new(
                keymap.overlay.memo_preview.fullscreen.display(),
                "全屏 / 退出全屏",
            ),
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.overlay.memo_preview.new_memo.display()),
                        Some(keymap.overlay.memo_preview.edit_memo.display()),
                        Some(keymap.overlay.memo_preview.delete_memo.display()),
                    ]
                    .into_iter(),
                ),
                "新建 / 编辑 / 删除笔记",
            ),
            HelpItem::new(keymap.overlay.memo_preview.refresh.display(), "刷新数据"),
            HelpItem::new(keymap.overlay.memo_preview.logout.display(), "退出登录"),
        ],
    }
}

fn memo_preview_navigation_section(keymap: &KeymapConfig) -> HelpSection {
    HelpSection {
        title: "预览浏览",
        items: vec![
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.overlay.memo_preview.prev_memo.display()),
                        Some(keymap.overlay.memo_preview.next_memo.display()),
                    ]
                    .into_iter(),
                ),
                "上一篇 / 下一篇",
            ),
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.overlay.memo_preview.scroll_up.display()),
                        Some(keymap.overlay.memo_preview.scroll_down.display()),
                    ]
                    .into_iter(),
                ),
                "上下滚动",
            ),
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.overlay.memo_preview.page_up.display()),
                        Some(keymap.overlay.memo_preview.page_down.display()),
                    ]
                    .into_iter(),
                ),
                "整页翻动",
            ),
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.overlay.memo_preview.scroll_top.display()),
                        Some(keymap.overlay.memo_preview.scroll_bottom.display()),
                    ]
                    .into_iter(),
                ),
                "当前笔记顶 / 底",
            ),
            HelpItem::new(
                combine_key_displays(
                    [
                        Some(keymap.overlay.memo_preview.jump_top.display()),
                        Some(keymap.overlay.memo_preview.jump_last_loaded.display()),
                    ]
                    .into_iter(),
                ),
                "已加载首篇 / 末篇",
            ),
        ],
    }
}

fn editor_command_help_section() -> HelpSection {
    HelpSection {
        title: "编辑命令",
        items: vec![
            HelpItem::new("Ctrl+S / :w", "保存"),
            HelpItem::new(":wq / :q", "保存退出 / 退出"),
            HelpItem::new(":", "进入命令模式"),
            HelpItem::new("Ctrl+P", "打开命令栏切换全屏 / 浮层"),
        ],
    }
}

fn editor_mode_help_section(mode: crate::tui::ratatui_vi::ViMode) -> HelpSection {
    match mode {
        crate::tui::ratatui_vi::ViMode::Normal => HelpSection {
            title: "普通模式",
            items: vec![
                HelpItem::new("i / a / I / A / o / O", "进入插入"),
                HelpItem::new("hjkl / ← →", "移动光标"),
                HelpItem::new("0 / ^ / $ / Home / End", "行首 / 非空白 / 行尾"),
                HelpItem::new("w / e / b", "单词跳转"),
                HelpItem::new("d{motion} / dd / x", "删除"),
                HelpItem::new("c{motion} / cc / C / S / r{char}", "改写 / 替换"),
                HelpItem::new("yy / y{motion} / p / P", "复制 / 粘贴"),
                HelpItem::new("u / Ctrl+R", "撤销 / 重做"),
                HelpItem::new("gg / G", "跳到首行 / 末行"),
            ],
        },
        crate::tui::ratatui_vi::ViMode::Insert => HelpSection {
            title: "插入模式",
            items: vec![
                HelpItem::new("输入", "直接输入文本"),
                HelpItem::new("Backspace / Delete", "删除字符"),
                HelpItem::new("Enter", "换行"),
                HelpItem::new("Tab", "插入制表符"),
                HelpItem::new("Esc", "返回普通模式"),
            ],
        },
        crate::tui::ratatui_vi::ViMode::Cmdline => HelpSection {
            title: "命令模式",
            items: vec![
                HelpItem::new("输入", "输入命令"),
                HelpItem::new("Backspace", "删除字符"),
                HelpItem::new("Enter", "执行命令"),
                HelpItem::new("Esc", "退出命令模式"),
            ],
        },
        crate::tui::ratatui_vi::ViMode::VisualLine | crate::tui::ratatui_vi::ViMode::VisualChar => {
            HelpSection {
                title: "可视模式",
                items: vec![
                    HelpItem::new("hjkl / ← →", "调整选择范围"),
                    HelpItem::new("d / c / y", "删除 / 改写 / 复制选区"),
                    HelpItem::new("Esc", "退出可视模式"),
                ],
            }
        }
    }
}

fn editor_tag_completion_section() -> HelpSection {
    HelpSection {
        title: "标签补全",
        items: vec![
            HelpItem::new("Tab", "切换候选"),
            HelpItem::new("Enter", "接受补全"),
            HelpItem::new("Space", "完成标签后继续输入"),
        ],
    }
}

fn combine_key_displays<I>(keys: I) -> String
where
    I: IntoIterator<Item = Option<String>>,
{
    let mut unique = Vec::new();
    for key in keys.into_iter().flatten() {
        let key = key.trim().to_string();
        if !key.is_empty() && !unique.contains(&key) {
            unique.push(key);
        }
    }
    unique.join(" / ")
}
