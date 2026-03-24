use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, Wrap},
};

use ratatui_expanded_clear::ExpandedClear;
use unicode_width::UnicodeWidthStr;

use crate::app::{Confirm, Screen, command};
use crate::config::{KeymapConfig, UiConfig};
use crate::ui::vm::{ConfirmVm, HelpVm};

struct HelpItem {
    keys: String,
    desc_lines: Vec<HelpDescLine>,
}

struct HelpDescLine {
    text: String,
    dim: bool,
}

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

    let mut sections: Vec<HelpSection> = Vec::new();
    let global_cmds: Vec<HelpItem> = command::all_commands()
        .iter()
        .filter(|c| command::is_global_command(c.id.as_ref()))
        .map(|c| {
            let desc_lines = vec![HelpDescLine {
                text: join_title_desc(
                    c.name.as_ref(),
                    c.description.as_deref().unwrap_or(""),
                    '：',
                ),
                dim: false,
            }];
            HelpItem {
                keys: command::shortcuts_text_for_command(c.id.as_ref(), keymap),
                desc_lines,
            }
        })
        .collect();
    if !global_cmds.is_empty() {
        sections.push(HelpSection {
            title: "全局命令",
            items: global_cmds,
        });
    }
    if vm.screen == Screen::Main {
        let main_cmds: Vec<HelpItem> = command::all_commands()
            .iter()
            .filter(|c| {
                !command::is_global_command(c.id.as_ref())
                    && command::command_available_on(c.id.as_ref(), Screen::Main)
            })
            .map(|c| {
                let desc_lines = vec![HelpDescLine {
                    text: join_title_desc(
                        c.name.as_ref(),
                        c.description.as_deref().unwrap_or(""),
                        '：',
                    ),
                    dim: false,
                }];
                HelpItem {
                    keys: command::shortcuts_text_for_command(c.id.as_ref(), keymap),
                    desc_lines,
                }
            })
            .collect();
        if !main_cmds.is_empty() {
            sections.push(HelpSection {
                title: "主界面命令",
                items: main_cmds,
            });
        }
    }

    match vm.screen {
        Screen::Login => sections.push(HelpSection {
            title: "登录",
            items: vec![
                HelpItem {
                    keys: keymap.screen.login.submit.display(),
                    desc_lines: help_desc_lines_from_raw("登录"),
                },
                HelpItem {
                    keys: format!(
                        "{} / {}",
                        keymap.screen.login.focus_next.display(),
                        keymap.screen.login.focus_prev.display()
                    ),
                    desc_lines: help_desc_lines_from_raw("切换输入（用户名/密码）"),
                },
                HelpItem {
                    keys: keymap.screen.login.go_register.display(),
                    desc_lines: help_desc_lines_from_raw("进入注册"),
                },
                HelpItem {
                    keys: keymap.screen.login.clear_inputs.display(),
                    desc_lines: help_desc_lines_from_raw("清空输入"),
                },
                HelpItem {
                    keys: keymap.screen.login.clear_session.display(),
                    desc_lines: help_desc_lines_from_raw("忘记登录"),
                },
                HelpItem {
                    keys: "输入".to_string(),
                    desc_lines: help_desc_lines_from_raw("直接键入字符 | Backspace 删除"),
                },
            ],
        }),
        Screen::Register => sections.push(HelpSection {
            title: "注册",
            items: vec![
                HelpItem {
                    keys: keymap.screen.register.submit.display(),
                    desc_lines: help_desc_lines_from_raw("注册"),
                },
                HelpItem {
                    keys: keymap.screen.register.back_to_login.display(),
                    desc_lines: help_desc_lines_from_raw("返回登录"),
                },
                HelpItem {
                    keys: format!(
                        "{} / {}",
                        keymap.screen.register.focus_next.display(),
                        keymap.screen.register.focus_prev.display()
                    ),
                    desc_lines: help_desc_lines_from_raw("切换输入（用户名/密码/昵称）"),
                },
                HelpItem {
                    keys: "输入".to_string(),
                    desc_lines: help_desc_lines_from_raw("直接键入字符 | Backspace 删除"),
                },
            ],
        }),
        Screen::Main => sections.extend([
            HelpSection {
                title: "标签焦点",
                items: vec![
                    HelpItem {
                        keys: "j / k".to_string(),
                        desc_lines: help_desc_lines_from_raw("上下移动"),
                    },
                    HelpItem {
                        keys: "J / K".to_string(),
                        desc_lines: help_desc_lines_from_raw("下一个/上一个同级节点"),
                    },
                    HelpItem {
                        keys: "h / l".to_string(),
                        desc_lines: help_desc_lines_from_raw("折叠/展开"),
                    },
                    HelpItem {
                        keys: "Enter".to_string(),
                        desc_lines: help_desc_lines_from_raw("切换到该标签并切到笔记焦点"),
                    },
                    HelpItem {
                        keys: "Ctrl+F".to_string(),
                        desc_lines: help_desc_lines_from_raw("搜索标签（支持中文、全拼、首字母）"),
                    },
                ],
            },
            HelpSection {
                title: "笔记焦点",
                items: vec![
                    HelpItem {
                        keys: format!(
                            "{} / {}",
                            keymap.main.memos.up.display(),
                            keymap.main.memos.down.display()
                        ),
                        desc_lines: help_desc_lines_from_raw("移动"),
                    },
                    HelpItem {
                        keys: format!(
                            "{} / {}",
                            keymap.main.memos.page_up.display(),
                            keymap.main.memos.page_down.display()
                        ),
                        desc_lines: help_desc_lines_from_raw("翻页"),
                    },
                    HelpItem {
                        keys: keymap.main.memos.jump_top.display(),
                        desc_lines: help_desc_lines_from_raw("顶"),
                    },
                    HelpItem {
                        keys: keymap.main.memos.jump_bottom.display(),
                        desc_lines: help_desc_lines_from_raw("底（已加载）"),
                    },
                    HelpItem {
                        keys: keymap.main.memos.open_preview.display(),
                        desc_lines: help_desc_lines_from_raw("打开预览浮层"),
                    },
                ],
            },
            HelpSection {
                title: "预览浮层",
                items: vec![
                    HelpItem {
                        keys: keymap.overlay.memo_preview.close.display(),
                        desc_lines: help_desc_lines_from_raw("关闭"),
                    },
                    HelpItem {
                        keys: keymap.overlay.memo_preview.fullscreen.display(),
                        desc_lines: help_desc_lines_from_raw("全屏/退出全屏"),
                    },
                    HelpItem {
                        keys: format!(
                            "{} / {}",
                            keymap.overlay.memo_preview.prev_memo.display(),
                            keymap.overlay.memo_preview.next_memo.display()
                        ),
                        desc_lines: help_desc_lines_from_raw("上一篇/下一篇"),
                    },
                    HelpItem {
                        keys: format!(
                            "{} / {}",
                            keymap.overlay.memo_preview.scroll_up.display(),
                            keymap.overlay.memo_preview.scroll_down.display()
                        ),
                        desc_lines: help_desc_lines_from_raw("滚动"),
                    },
                    HelpItem {
                        keys: format!(
                            "{} / {}",
                            keymap.overlay.memo_preview.page_up.display(),
                            keymap.overlay.memo_preview.page_down.display()
                        ),
                        desc_lines: help_desc_lines_from_raw("翻页"),
                    },
                    HelpItem {
                        keys: keymap.overlay.memo_preview.jump_top.display(),
                        desc_lines: help_desc_lines_from_raw("顶（已加载第一条）"),
                    },
                    HelpItem {
                        keys: keymap.overlay.memo_preview.jump_last_loaded.display(),
                        desc_lines: help_desc_lines_from_raw("底（已加载）"),
                    },
                    HelpItem {
                        keys: format!(
                            "{} / {}",
                            keymap.overlay.memo_preview.scroll_top.display(),
                            keymap.overlay.memo_preview.scroll_bottom.display()
                        ),
                        desc_lines: help_desc_lines_from_raw("顶/底（当前笔记）"),
                    },
                ],
            },
        ]),
        Screen::Editor => sections.push(HelpSection {
            title: "编辑器",
            items: vec![
                HelpItem {
                    keys: "Ctrl+S/:w".to_string(),
                    desc_lines: help_desc_lines_from_raw("保存（不退出）"),
                },
                HelpItem {
                    keys: ":wq".to_string(),
                    desc_lines: help_desc_lines_from_raw("保存并退出"),
                },
                HelpItem {
                    keys: ":q".to_string(),
                    desc_lines: help_desc_lines_from_raw("退出（若有修改将提示确认）"),
                },
                HelpItem {
                    keys: "Esc".to_string(),
                    desc_lines: help_desc_lines_from_raw("退出插入 | 取消命令行"),
                },
                HelpItem {
                    keys: "i/a/A/I".to_string(),
                    desc_lines: help_desc_lines_from_raw("进入插入"),
                },
                HelpItem {
                    keys: ":".to_string(),
                    desc_lines: help_desc_lines_from_raw("命令行（:w/:wq/:q）"),
                },
                HelpItem {
                    keys: "hjkl/←→↑↓".to_string(),
                    desc_lines: help_desc_lines_from_raw("移动"),
                },
                HelpItem {
                    keys: "0/$/Home/End".to_string(),
                    desc_lines: help_desc_lines_from_raw("行首/行尾"),
                },
                HelpItem {
                    keys: "^".to_string(),
                    desc_lines: help_desc_lines_from_raw("行内首个非空白"),
                },
                HelpItem {
                    keys: "w/W/e/E/b/B".to_string(),
                    desc_lines: help_desc_lines_from_raw("单词跳转"),
                },
                HelpItem {
                    keys: "dw/de/d$".to_string(),
                    desc_lines: help_desc_lines_from_raw("删除到词首/词尾/行尾"),
                },
                HelpItem {
                    keys: "cw/ce/c$/cc/C/S".to_string(),
                    desc_lines: help_desc_lines_from_raw("改写并进入插入"),
                },
                HelpItem {
                    keys: "dd".to_string(),
                    desc_lines: help_desc_lines_from_raw("删除整行"),
                },
                HelpItem {
                    keys: "x".to_string(),
                    desc_lines: help_desc_lines_from_raw("删除光标字符"),
                },
                HelpItem {
                    keys: "r{char}".to_string(),
                    desc_lines: help_desc_lines_from_raw("替换光标字符"),
                },
                HelpItem {
                    keys: "yy/y{motion}".to_string(),
                    desc_lines: help_desc_lines_from_raw("复制"),
                },
                HelpItem {
                    keys: "p/P".to_string(),
                    desc_lines: help_desc_lines_from_raw("粘贴"),
                },
                HelpItem {
                    keys: "u/Ctrl+R".to_string(),
                    desc_lines: help_desc_lines_from_raw("撤销/重做"),
                },
                HelpItem {
                    keys: "o/O".to_string(),
                    desc_lines: help_desc_lines_from_raw("下/上插入一行（进入插入）"),
                },
                HelpItem {
                    keys: "gg/G".to_string(),
                    desc_lines: help_desc_lines_from_raw("首行/末行"),
                },
                HelpItem {
                    keys: "输入".to_string(),
                    desc_lines: help_desc_lines_from_raw(
                        "插入模式下直接键入 | Backspace/Delete 删除",
                    ),
                },
                HelpItem {
                    keys: "Enter".to_string(),
                    desc_lines: help_desc_lines_from_raw("换行"),
                },
                HelpItem {
                    keys: "Tab".to_string(),
                    desc_lines: help_desc_lines_from_raw("插入制表符"),
                },
            ],
        }),
    }

    let key_style = Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD);
    let title_style = Style::default().add_modifier(Modifier::BOLD);
    let dim_style = Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::DIM);
    let footer_style = Style::default().fg(Color::DarkGray);

    let ec = &ui.overlay.expanded_clear;
    f.render_widget(
        ExpandedClear::new(Clear)
            .bounds(f.area())
            .expand(ec.top, ec.right, ec.bottom, ec.left),
        area,
    );

    let title = format!(" 帮助（{}） ", help_screen_label(vm.screen));
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .padding(Padding::uniform(1))
        .title(title);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let root_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);
    let content_area = root_chunks[0];
    let footer_area = root_chunks[1];

    let use_two_columns = content_area.width >= cfg.two_column_min_width
        && content_area.height >= cfg.two_column_min_height;
    let max_scroll = if use_two_columns {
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
    };

    let footer_text = {
        let km = &keymap.overlay.help;
        let close = km.close.display();
        let scroll_up = km.scroll_up.display();
        let scroll_down = km.scroll_down.display();
        let page_up = km.page_up.display();
        let page_down = km.page_down.display();
        let top = km.scroll_top.display();
        let bottom = km.scroll_bottom.display();
        format!(
            "{close} 关闭  ({scroll_up})/({scroll_down}) 滚动  ({page_up})/({page_down}) 翻页  ({top})/({bottom}) 顶/底"
        )
    };
    let footer = Paragraph::new(Line::from(Span::styled(footer_text, footer_style)))
        .alignment(Alignment::Left);
    f.render_widget(footer, footer_area);
    max_scroll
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
        Confirm::DeleteMemo { .. } => (" 确认删除 ", delete_memo_confirm_body(), "确认删除"),
        Confirm::DiscardEditor => (
            " 丢弃更改 ",
            vec![
                Line::from("检测到未保存的更改。"),
                Line::from("确认丢弃并返回？"),
                Line::from(""),
            ],
            "丢弃更改",
        ),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(title);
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

    let primary_style = Style::default()
        .fg(Color::Black)
        .bg(Color::LightCyan)
        .add_modifier(Modifier::BOLD);
    let secondary_style = Style::default().fg(Color::DarkGray);
    let yes_key = keymap.overlay.confirm.yes.display();
    let no_key = keymap.overlay.confirm.no.display();

    let primary = Paragraph::new(Line::from(vec![
        Span::raw(primary_label),
        Span::raw(" "),
        Span::styled(yes_key, primary_style),
    ]))
    .style(primary_style)
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .style(primary_style),
    );
    f.render_widget(primary, btn_chunks[0]);

    let cancel = Paragraph::new(Line::from(vec![
        Span::raw("取消"),
        Span::raw(" "),
        Span::styled(
            no_key,
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        ),
    ]))
    .style(secondary_style)
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .style(secondary_style),
    );
    f.render_widget(cancel, btn_chunks[2]);
}

pub(crate) fn draw_tag_picker(
    f: &mut Frame<'_>,
    tag_state: &mut ratatui_tree::TreeState<String, ()>,
    ui: &UiConfig,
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

    let footer_style = Style::default().fg(Color::DarkGray);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .padding(Padding::uniform(1))
        .title(if tag_state.is_search_active() {
            " 选择标签 · 搜索 "
        } else {
            " 选择标签 "
        });
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    f.render_stateful_widget(ratatui_tree::TreeWidget::default(), chunks[0], tag_state);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            if tag_state.is_search_active() {
                "Enter 选中 · Esc 取消搜索"
            } else {
                "Ctrl+F 搜索 · Enter 选择 · Esc 关闭"
            },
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

fn join_title_desc(title: &str, desc: &str, sep: char) -> String {
    let title = title.trim();
    let desc = desc.trim();
    if title.is_empty() {
        return desc.to_string();
    }
    if desc.is_empty() {
        return title.to_string();
    }
    format!("{}{}{}", title, sep, desc)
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

fn help_screen_label(screen: Screen) -> &'static str {
    match screen {
        Screen::Login => "登录",
        Screen::Register => "注册",
        Screen::Main => "主界面",
        Screen::Editor => "编辑器",
    }
}

#[cfg(test)]
mod tests {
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
}
