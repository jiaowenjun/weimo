mod content;
mod layout;
mod model;

use crate::tui::ratatui_expanded_clear::ExpandedClear;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    prelude::Frame,
    style::{Modifier, Style},
    text::Text,
    widgets::{Clear, Padding, Paragraph, Wrap},
};

use crate::config::{KeymapConfig, UiConfig};
use crate::ui::interaction::help_context_label;
use crate::ui::vm::HelpVm;

use super::super::chrome;
use super::shared::centered_rect;
use content::help_sections;
use layout::{help_uses_two_columns, render_help_lines, split_help_sections_balanced};

pub(crate) fn draw_help(
    f: &mut Frame<'_>,
    vm: HelpVm,
    scroll: u16,
    keymap: &KeymapConfig,
    ui: &UiConfig,
) -> u16 {
    let cfg = &ui.overlay.help;
    let area = centered_rect(cfg.percent_x, cfg.percent_y, f.area());
    let sections = help_sections(vm.context, keymap);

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

    if help_uses_two_columns(content_area, cfg, &sections) {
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

#[cfg(test)]
mod tests {
    use crate::config::AppConfig;
    use crate::tui::ratatui_vi::ViMode;
    use crate::ui::interaction::help_context_label;
    use crate::ui::vm::HelpContext;
    use ratatui::layout::Rect;

    use super::content::help_sections;
    use super::layout::help_uses_two_columns;
    use super::model::{HelpItem, HelpSection};

    #[test]
    fn help_sections_for_tag_search_hide_main_actions() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpContext::MainTags {
                search_active: true,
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
            HelpContext::MainTags {
                search_active: false,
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
        let sections = help_sections(HelpContext::MemoPreview, &cfg.keymap);

        let titles: Vec<&str> = sections.iter().map(|section| section.title).collect();

        assert_eq!(titles, vec!["通用", "预览操作", "预览浏览"]);
        assert!(!sections.iter().any(|section| section.title == "主界面操作"));
    }

    #[test]
    fn help_sections_for_memos_use_t_for_tags_without_workspace_pane_cycle() {
        let cfg = AppConfig::default();
        let sections = help_sections(
            HelpContext::MainMemos {
                sidebar_visible: true,
                search_editing: false,
                search_applied: false,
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
            HelpContext::MainTags {
                search_active: false,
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
            HelpContext::MainMemos {
                sidebar_visible: true,
                search_editing: true,
                search_applied: false,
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
            HelpContext::MainMemos {
                sidebar_visible: true,
                search_editing: false,
                search_applied: true,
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
            HelpContext::Editor {
                mode: ViMode::Insert,
                tag_completion_active: true,
            },
            &cfg.keymap,
        );
        let without_completion = help_sections(
            HelpContext::Editor {
                mode: ViMode::Insert,
                tag_completion_active: false,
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
            HelpContext::Editor {
                mode: ViMode::Normal,
                tag_completion_active: false,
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
}
