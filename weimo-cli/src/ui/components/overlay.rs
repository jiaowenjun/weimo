use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Clear, Padding, Paragraph, Wrap},
};

use ratatui_expanded_clear::ExpandedClear;
use unicode_width::UnicodeWidthStr;

use crate::app::Confirm;
use crate::config::{KeymapConfig, UiConfig, UiHelpOverlayConfig};
use crate::ui::vm::{ConfirmVm, HelpContext, HelpVm};

use super::{chrome, tag_view};

const HELP_MIN_COLUMN_WIDTH: u16 = 28;

#[derive(Debug, Clone, PartialEq, Eq)]
struct HelpItem {
    keys: String,
    desc_lines: Vec<HelpDescLine>,
}

impl HelpItem {
    fn new(keys: impl Into<String>, desc: &str) -> Self {
        Self {
            keys: keys.into(),
            desc_lines: help_desc_lines_from_raw(desc),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HelpDescLine {
    text: String,
    dim: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HelpSection {
    title: &'static str,
    items: Vec<HelpItem>,
}

pub(crate) fn draw_help(
    f: &mut Frame<'_>,
    vm: HelpVm,
    scroll: u16,
    keymap: &KeymapConfig,
    ui: &UiConfig,
) -> u16 {
    let cfg = &ui.overlay.help;
    let area = centered_rect(cfg.percent_x, cfg.percent_y, f.area());
    let sections = help_sections(vm, keymap);

    let key_style = chrome::selected_style();
    let title_style = Style::default().add_modifier(Modifier::BOLD);
    let dim_style = chrome::muted_style();

    let ec = &ui.overlay.expanded_clear;
    f.render_widget(
        ExpandedClear::new(Clear)
            .bounds(f.area())
            .expand(ec.top, ec.right, ec.bottom, ec.left),
        area,
    );

    let title = format!("帮助 · {}", help_context_label(vm.context));
    let block = chrome::modal_block(chrome::title(title, false)).padding(Padding::uniform(1));
    let content_area = block.inner(area);
    f.render_widget(block, area);

    let use_two_columns = help_uses_two_columns(content_area, cfg, &sections);
    if use_two_columns {
        let col_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(50),
                Constraint::Length(cfg.column_gap_width),
                Constraint::Percentage(50),
            ])
            .split(content_area);

        let (left_sections, right_sections) = split_help_sections_balanced(sections);
        let left_lines = render_help_lines(left_sections, key_style, title_style, dim_style);
        let right_lines = render_help_lines(right_sections, key_style, title_style, dim_style);
        let visible = content_area.height as usize;
        let total = left_lines.len().max(right_lines.len());
        let max_scroll = total.saturating_sub(visible) as u16;
        let scroll = scroll.min(max_scroll);

        let left = Paragraph::new(Text::from(left_lines))
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0));
        let right = Paragraph::new(Text::from(right_lines))
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0));
        f.render_widget(left, col_chunks[0]);
        f.render_widget(right, col_chunks[2]);
        max_scroll
    } else {
        let lines = render_help_lines(sections, key_style, title_style, dim_style);
        let visible = content_area.height as usize;
        let max_scroll = lines.len().saturating_sub(visible) as u16;
        let scroll = scroll.min(max_scroll);
        let body = Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0));
        f.render_widget(body, content_area);
        max_scroll
    }
}

fn help_sections(vm: HelpVm, keymap: &KeymapConfig) -> Vec<HelpSection> {
    let mut sections = vec![global_help_section(vm.context, keymap)];

    match vm.context {
        HelpContext::Login => sections.push(login_help_section(keymap)),
        HelpContext::Register => sections.push(register_help_section(keymap)),
        HelpContext::MainTags {
            search_active: false,
        } => sections.extend([main_tags_actions_section(keymap), tag_tree_help_section()]),
        HelpContext::MainTags {
            search_active: true,
        } => sections.push(tag_search_help_section()),
        HelpContext::MainMemos {
            sidebar_visible: _,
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
        .filter(|s| !s.items.is_empty())
        .collect()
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

fn editor_mode_help_section(mode: ratatui_vi::ViMode) -> HelpSection {
    match mode {
        ratatui_vi::ViMode::Normal => HelpSection {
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
        ratatui_vi::ViMode::Insert => HelpSection {
            title: "插入模式",
            items: vec![
                HelpItem::new("输入", "直接输入文本"),
                HelpItem::new("Backspace / Delete", "删除字符"),
                HelpItem::new("Enter", "换行"),
                HelpItem::new("Tab", "插入制表符"),
                HelpItem::new("Esc", "返回普通模式"),
            ],
        },
        ratatui_vi::ViMode::Cmdline => HelpSection {
            title: "命令模式",
            items: vec![
                HelpItem::new("输入", "输入命令"),
                HelpItem::new("Backspace", "删除字符"),
                HelpItem::new("Enter", "执行命令"),
                HelpItem::new("Esc", "退出命令模式"),
            ],
        },
        ratatui_vi::ViMode::VisualLine | ratatui_vi::ViMode::VisualChar => HelpSection {
            title: "可视模式",
            items: vec![
                HelpItem::new("hjkl / ← →", "调整选择范围"),
                HelpItem::new("d / c / y", "删除 / 改写 / 复制选区"),
                HelpItem::new("Esc", "退出可视模式"),
            ],
        },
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

fn help_uses_two_columns(
    content_area: Rect,
    cfg: &UiHelpOverlayConfig,
    sections: &[HelpSection],
) -> bool {
    if sections.len() < 2
        || content_area.width < cfg.two_column_min_width
        || content_area.height < cfg.two_column_min_height
    {
        return false;
    }

    let usable_width = content_area.width.saturating_sub(cfg.column_gap_width);
    usable_width / 2 >= HELP_MIN_COLUMN_WIDTH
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

pub(crate) fn draw_confirm(f: &mut Frame<'_>, vm: ConfirmVm, keymap: &KeymapConfig, ui: &UiConfig) {
    let cfg = &ui.overlay.confirm;
    let area = centered_rect(cfg.percent_x, cfg.percent_y, f.area());
    let ec = &ui.overlay.expanded_clear;
    f.render_widget(
        ExpandedClear::new(Clear)
            .bounds(f.area())
            .expand(ec.top, ec.right, ec.bottom, ec.left),
        area,
    );

    let (title, body, primary_label) = match vm.confirm {
        Confirm::DeleteMemo { .. } => ("删除笔记", delete_memo_confirm_body(), "确认删除"),
        Confirm::DiscardEditor => (
            "丢弃更改",
            vec![
                Line::from("检测到未保存的更改。"),
                Line::from("确认丢弃并返回？"),
                Line::from(""),
            ],
            "丢弃更改",
        ),
    };

    let block = chrome::modal_block(chrome::title(title, false));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(cfg.button_row_height),
        ])
        .split(inner);

    let dialog = Paragraph::new(Text::from(body)).wrap(Wrap { trim: false });
    f.render_widget(dialog, chunks[0]);

    let btn_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(cfg.button_left_percent),
            Constraint::Percentage(cfg.button_gap_percent),
            Constraint::Percentage(cfg.button_right_percent),
        ])
        .split(chunks[1]);

    let primary_style = chrome::primary_style();
    let secondary_style = chrome::muted_style();
    let yes_key = keymap.overlay.confirm.yes.display();
    let no_key = keymap.overlay.confirm.no.display();

    let primary = Paragraph::new(Line::from(vec![
        Span::raw(primary_label),
        Span::raw(" "),
        Span::styled(yes_key, primary_style),
    ]))
    .style(primary_style)
    .alignment(Alignment::Center)
    .block(chrome::plain_rounded_block().border_style(primary_style));
    f.render_widget(primary, btn_chunks[0]);

    let cancel = Paragraph::new(Line::from(vec![
        Span::raw("取消"),
        Span::raw(" "),
        Span::styled(no_key, chrome::muted_style().add_modifier(Modifier::BOLD)),
    ]))
    .style(secondary_style)
    .alignment(Alignment::Center)
    .block(chrome::plain_rounded_block().border_style(secondary_style));
    f.render_widget(cancel, btn_chunks[2]);
}

pub(crate) fn draw_tag_picker(
    f: &mut Frame<'_>,
    tag_state: &mut ratatui_tree::TreeState<String, ()>,
    ui: &UiConfig,
    focused: bool,
) {
    let cfg = &ui.overlay.tag_picker;
    let area = centered_rect(cfg.percent_x, cfg.percent_y, f.area());
    let ec = &ui.overlay.expanded_clear;
    f.render_widget(
        ExpandedClear::new(Clear)
            .bounds(f.area())
            .expand(ec.top, ec.right, ec.bottom, ec.left),
        area,
    );

    let footer_style = chrome::muted_style();
    let block = chrome::rounded_block(
        tag_view::block_title(tag_state.is_search_active(), focused),
        focused,
    )
    .padding(Padding::uniform(1));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    f.render_stateful_widget(
        ratatui_tree::TreeWidget::default().highlight_style(chrome::selected_style()),
        chunks[0],
        tag_state,
    );
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            tag_view::overlay_footer(tag_state.is_search_active()),
            footer_style,
        )))
        .alignment(Alignment::Left),
        chunks[1],
    );
}

fn delete_memo_confirm_body() -> Vec<Line<'static>> {
    vec![
        Line::from("将删除当前笔记。"),
        Line::from("此操作不可撤销。"),
        Line::from(""),
    ]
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

fn estimate_help_section_height(section: &HelpSection) -> usize {
    let mut height = 1;
    for item in &section.items {
        height += item.desc_lines.len().max(1);
    }
    height
}

fn split_help_sections_balanced(
    sections: Vec<HelpSection>,
) -> (Vec<HelpSection>, Vec<HelpSection>) {
    let mut left: Vec<HelpSection> = Vec::new();
    let mut right: Vec<HelpSection> = Vec::new();
    let mut left_height: usize = 0;
    let mut right_height: usize = 0;

    for section in sections {
        let section_height = estimate_help_section_height(&section) + 1;
        if left_height <= right_height {
            left_height += section_height;
            left.push(section);
        } else {
            right_height += section_height;
            right.push(section);
        }
    }

    (left, right)
}

fn render_help_lines(
    sections: Vec<HelpSection>,
    key_style: Style,
    title_style: Style,
    dim_style: Style,
) -> Vec<Line<'static>> {
    let key_col_width = sections
        .iter()
        .flat_map(|s| s.items.iter())
        .map(|i| i.keys.width())
        .max()
        .unwrap_or(0);

    let mut lines: Vec<Line<'static>> = Vec::new();
    for (idx, section) in sections.into_iter().enumerate() {
        if idx != 0 {
            lines.push(Line::from(""));
        }
        lines.push(Line::from(Span::styled(section.title, title_style)));
        for item in section.items {
            let key_width = item.keys.width();
            let key_padding = " ".repeat(key_col_width.saturating_sub(key_width));
            let key_padded = format!("{}{}", item.keys, key_padding);

            if let Some(first) = item.desc_lines.first() {
                let style = if first.dim {
                    dim_style
                } else {
                    Style::default()
                };
                lines.push(Line::from(vec![
                    Span::styled(key_padded, key_style),
                    Span::raw("  "),
                    Span::styled(first.text.clone(), style),
                ]));
            }
            for seg in item.desc_lines.iter().skip(1) {
                let style = if seg.dim { dim_style } else { Style::default() };
                lines.push(Line::from(vec![
                    Span::raw(" ".repeat(key_col_width)),
                    Span::raw("  "),
                    Span::styled(seg.text.clone(), style),
                ]));
            }
        }
    }

    lines
}

fn help_desc_lines_from_raw(desc: &str) -> Vec<HelpDescLine> {
    let segments: Vec<&str> = desc.split(" | ").collect();
    if segments.is_empty() {
        return vec![HelpDescLine {
            text: desc.to_string(),
            dim: false,
        }];
    }
    segments
        .into_iter()
        .enumerate()
        .map(|(idx, seg)| HelpDescLine {
            text: seg.trim().to_string(),
            dim: idx != 0,
        })
        .collect()
}

fn help_context_label(context: HelpContext) -> &'static str {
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
            ratatui_vi::ViMode::Normal => "编辑器·普通模式",
            ratatui_vi::ViMode::Insert => "编辑器·插入模式",
            ratatui_vi::ViMode::Cmdline => "编辑器·命令模式",
            ratatui_vi::ViMode::VisualLine | ratatui_vi::ViMode::VisualChar => "编辑器·可视模式",
        },
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect, style::Color};
    use ratatui_tree::{TreeNode, TreeState};
    use ratatui_vi::ViMode;

    use crate::config::AppConfig;
    use crate::ui::vm::HelpContext;

    use super::*;

    #[test]
    fn delete_memo_confirm_body_omits_memo_id() {
        let body = delete_memo_confirm_body();
        let text = body
            .iter()
            .flat_map(|line| line.spans.iter().map(|span| span.content.as_ref()))
            .collect::<String>();

        assert!(text.contains("将删除当前笔记。"));
        assert!(!text.contains('#'));
    }

    #[test]
    fn tag_picker_border_and_title_highlight_when_focused() {
        let buffer = render_tag_picker(true);

        assert_eq!(cell_style_for_symbol(&buffer, "╭").fg, Some(Color::Yellow));
        assert_eq!(cell_style_for_symbol(&buffer, "标").fg, Some(Color::Yellow));
    }

    #[test]
    fn tag_picker_border_and_title_remain_gray_when_unfocused() {
        let buffer = render_tag_picker(false);

        assert_eq!(cell_style_for_symbol(&buffer, "╭").fg, Some(Color::Gray));
        assert_eq!(cell_style_for_symbol(&buffer, "标").fg, Some(Color::Gray));
    }

    #[test]
    fn help_sections_for_tag_search_hide_main_actions() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpVm {
                context: HelpContext::MainTags {
                    search_active: true,
                },
            },
            &cfg.keymap,
        );

        let titles: Vec<&str> = sections.iter().map(|section| section.title).collect();

        assert_eq!(titles, vec!["通用", "标签搜索"]);
        let tag_search = sections
            .iter()
            .find(|section| section.title == "标签搜索")
            .expect("missing tag search section");
        assert!(
            tag_search
                .items
                .iter()
                .any(|item| item.keys == "j / k" && item.desc_lines[0].text == "上下移动")
        );
        assert!(
            tag_search
                .items
                .iter()
                .all(|item| !item.keys.contains("Tab") && !item.keys.contains("BackTab"))
        );
    }

    #[test]
    fn help_sections_for_tag_tree_use_j_k_without_up_down() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpVm {
                context: HelpContext::MainTags {
                    search_active: false,
                },
            },
            &cfg.keymap,
        );

        let tag_tree = sections
            .iter()
            .find(|section| section.title == "标签树")
            .expect("missing tag tree section");

        assert!(
            tag_tree
                .items
                .iter()
                .any(|item| item.keys == "j / k" && item.desc_lines[0].text == "上下移动")
        );
        assert!(
            tag_tree
                .items
                .iter()
                .all(|item| !item.keys.contains('↑') && !item.keys.contains('↓'))
        );
    }

    #[test]
    fn help_sections_for_memo_preview_only_show_preview_sections() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpVm {
                context: HelpContext::MemoPreview,
            },
            &cfg.keymap,
        );

        let titles: Vec<&str> = sections.iter().map(|section| section.title).collect();

        assert_eq!(titles, vec!["通用", "预览操作", "预览浏览"]);
        assert!(!sections.iter().any(|section| section.title == "主界面操作"));
    }

    #[test]
    fn help_sections_for_memos_use_t_for_tags_without_workspace_pane_cycle() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpVm {
                context: HelpContext::MainMemos {
                    sidebar_visible: true,
                    search_editing: false,
                    search_applied: false,
                },
            },
            &cfg.keymap,
        );

        let actions = sections
            .iter()
            .find(|section| section.title == "主界面操作")
            .expect("missing main actions section");
        assert!(
            actions
                .items
                .iter()
                .any(|item| item.keys == "t" && item.desc_lines[0].text == "切到标签树")
        );
        assert!(
            actions
                .items
                .iter()
                .all(|item| item.desc_lines[0].text != "切换工作区窗格")
        );

        let memo_list = sections
            .iter()
            .find(|section| section.title == "笔记列表")
            .expect("missing memo list section");
        assert!(
            memo_list
                .items
                .iter()
                .all(|item| item.desc_lines[0].text != "返回标签树")
        );
    }

    #[test]
    fn help_sections_for_tags_include_escape_back_to_memos() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpVm {
                context: HelpContext::MainTags {
                    search_active: false,
                },
            },
            &cfg.keymap,
        );

        let actions = sections
            .iter()
            .find(|section| section.title == "主界面操作")
            .expect("missing main actions section");
        assert!(
            actions
                .items
                .iter()
                .any(|item| item.keys == "Esc" && item.desc_lines[0].text == "切到笔记列表")
        );
    }

    #[test]
    fn help_sections_for_active_memo_search_focus_on_search_controls() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpVm {
                context: HelpContext::MainMemos {
                    sidebar_visible: true,
                    search_editing: true,
                    search_applied: false,
                },
            },
            &cfg.keymap,
        );

        let titles: Vec<&str> = sections.iter().map(|section| section.title).collect();
        assert_eq!(titles, vec!["通用", "笔记搜索"]);
        assert!(
            sections[1]
                .items
                .iter()
                .any(|item| item.keys == "Enter" && item.desc_lines[0].text == "应用搜索")
        );
    }

    #[test]
    fn help_sections_for_applied_memo_search_show_space_only_preview_shortcut() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpVm {
                context: HelpContext::MainMemos {
                    sidebar_visible: true,
                    search_editing: false,
                    search_applied: true,
                },
            },
            &cfg.keymap,
        );

        let search = sections
            .iter()
            .find(|section| section.title == "笔记搜索")
            .expect("missing memo search section");
        assert!(search.items.iter().any(|item| {
            item.keys == "Space" && item.desc_lines[0].text == "打开当前笔记预览"
        }));
        assert!(
            !search
                .items
                .iter()
                .any(|item| item.keys.contains("Enter / Space"))
        );
    }

    #[test]
    fn help_sections_for_editor_insert_show_tag_completion_only_when_active() {
        let cfg = AppConfig::default();
        let with_completion = help_sections(
            HelpVm {
                context: HelpContext::Editor {
                    mode: ViMode::Insert,
                    tag_completion_active: true,
                },
            },
            &cfg.keymap,
        );
        let without_completion = help_sections(
            HelpVm {
                context: HelpContext::Editor {
                    mode: ViMode::Insert,
                    tag_completion_active: false,
                },
            },
            &cfg.keymap,
        );

        assert!(
            with_completion
                .iter()
                .any(|section| section.title == "标签补全")
        );
        let completion = with_completion
            .iter()
            .find(|section| section.title == "标签补全")
            .expect("missing tag completion section");
        assert!(
            completion
                .items
                .iter()
                .any(|item| item.keys == "Tab" && item.desc_lines[0].text == "切换候选")
        );
        assert!(
            completion
                .items
                .iter()
                .all(|item| !item.keys.contains("BackTab"))
        );
        assert!(
            without_completion
                .iter()
                .all(|section| section.title != "标签补全")
        );
    }

    #[test]
    fn help_sections_for_editor_normal_do_not_advertise_up_down_arrows() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpVm {
                context: HelpContext::Editor {
                    mode: ViMode::Normal,
                    tag_completion_active: false,
                },
            },
            &cfg.keymap,
        );

        let normal = sections
            .iter()
            .find(|section| section.title == "普通模式")
            .expect("missing normal section");

        assert!(
            normal
                .items
                .iter()
                .any(|item| item.keys == "hjkl / ← →" && item.desc_lines[0].text == "移动光标")
        );
        assert!(
            normal
                .items
                .iter()
                .all(|item| !item.keys.contains('↑') && !item.keys.contains('↓'))
        );
    }

    #[test]
    fn help_two_columns_require_enough_width_height_and_sections() {
        let cfg = AppConfig::default().ui.overlay.help;
        let sections = vec![
            HelpSection {
                title: "一",
                items: vec![HelpItem::new("a", "b")],
            },
            HelpSection {
                title: "二",
                items: vec![HelpItem::new("c", "d")],
            },
        ];

        assert!(help_uses_two_columns(
            Rect::new(0, 0, 90, 12),
            &cfg,
            &sections
        ));
        assert!(!help_uses_two_columns(
            Rect::new(0, 0, 70, 12),
            &cfg,
            &sections
        ));
        assert!(!help_uses_two_columns(
            Rect::new(0, 0, 90, 6),
            &cfg,
            &sections
        ));
        assert!(!help_uses_two_columns(
            Rect::new(0, 0, 90, 12),
            &cfg,
            &sections[..1]
        ));
    }

    #[test]
    fn help_context_label_reflects_editor_mode() {
        assert_eq!(
            help_context_label(HelpContext::Editor {
                mode: ViMode::Insert,
                tag_completion_active: false,
            }),
            "编辑器·插入模式"
        );
    }

    fn render_tag_picker(focused: bool) -> Buffer {
        let area = Rect::new(0, 0, 40, 12);
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut tag_state = sample_tag_state();

        terminal
            .draw(|f| draw_tag_picker(f, &mut tag_state, &AppConfig::default().ui, focused))
            .unwrap();

        terminal.backend().buffer().clone()
    }

    fn sample_tag_state() -> TreeState<String, ()> {
        let tree =
            TreeNode::new(String::new(), "全部".to_string(), ()).children(vec![TreeNode::new(
                "docs".to_string(),
                "文档".to_string(),
                (),
            )]);
        let mut state = TreeState::new(tree);
        state.expand(&String::new());
        let _ = state.select_id(&"docs".to_string());
        state
    }

    fn cell_style_for_symbol(buffer: &Buffer, symbol: &str) -> ratatui::style::Style {
        buffer
            .content()
            .iter()
            .find(|cell| cell.symbol() == symbol)
            .unwrap_or_else(|| panic!("symbol {symbol} not found in buffer"))
            .style()
    }
}
