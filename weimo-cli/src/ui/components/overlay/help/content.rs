use crate::config::KeymapConfig;
use crate::ui::interaction::{
    HelpContext, InteractionItem, InteractionSection, shared_interaction_sections,
};

use super::model::{HelpItem, HelpSection};

pub(super) fn help_sections(context: HelpContext, keymap: &KeymapConfig) -> Vec<HelpSection> {
    let mut sections = vec![global_help_section(context, keymap)];

    if let Some(shared_sections) = shared_interaction_sections(context, keymap) {
        sections.extend(
            shared_sections
                .into_iter()
                .filter_map(help_section_from_interaction),
        );
    } else {
        match context {
            HelpContext::Login => sections.push(login_help_section(keymap)),
            HelpContext::Register => sections.push(register_help_section(keymap)),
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
            HelpContext::MainTags { .. }
            | HelpContext::MainMemos { .. }
            | HelpContext::TagPicker { .. }
            | HelpContext::MemoPreview => {}
        }
    }

    sections
        .into_iter()
        .filter(|section| !section.items.is_empty())
        .collect()
}

fn help_section_from_interaction(section: InteractionSection) -> Option<HelpSection> {
    let items = section
        .items
        .into_iter()
        .filter_map(help_item_from_interaction)
        .collect::<Vec<_>>();

    if items.is_empty() {
        None
    } else {
        Some(HelpSection {
            title: section.title,
            items,
        })
    }
}

fn help_item_from_interaction(item: InteractionItem) -> Option<HelpItem> {
    Some(HelpItem::new(item.keys, item.help_desc?))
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
