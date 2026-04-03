use crate::config::KeymapConfig;

use super::context::HelpContext;
use super::keys::combine_help_keys;
use super::model::{DockHintRole, InteractionItem, InteractionSection};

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

    InteractionSection {
        title: "笔记搜索",
        items,
    }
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
