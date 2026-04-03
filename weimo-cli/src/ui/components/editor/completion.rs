use ratatui::{
    layout::Rect,
    prelude::Frame,
    widgets::{Clear, List, ListItem, ListState},
};
use unicode_width::UnicodeWidthStr;

use crate::ui::vm::EditorTagCompletionVm;

use super::chrome;

pub(super) fn draw_tag_completion_popup(
    f: &mut Frame<'_>,
    bounds: Rect,
    completion: &EditorTagCompletionVm,
    cursor_pos: (u16, u16),
) {
    let title = " 标签补全 Enter/Tab ";
    let max_visible = 6usize;
    let total = completion.session.suggestions.len();
    if total == 0 {
        return;
    }

    let selected = completion.selected.min(total.saturating_sub(1));
    let (start, end) = visible_window(total, selected, max_visible);
    let visible = &completion.session.suggestions[start..end];
    let visible_selected = selected.saturating_sub(start);
    let item_labels: Vec<String> = visible.iter().map(completion_item_label).collect();
    let content_width = item_labels
        .iter()
        .map(|label| UnicodeWidthStr::width(label.as_str()))
        .max()
        .unwrap_or(0)
        .max(UnicodeWidthStr::width(title));
    let width = (content_width as u16)
        .saturating_add(2)
        .min(bounds.width.max(1));
    let height = (visible.len() as u16)
        .saturating_add(2)
        .min(bounds.height.max(1));
    let popup = popup_area(bounds, cursor_pos, width.max(1), height.max(1));

    let items: Vec<ListItem> = item_labels.into_iter().map(ListItem::new).collect();
    let list = List::new(items)
        .block(chrome::modal_block(chrome::title(title, false)))
        .highlight_style(chrome::selected_style())
        .highlight_symbol("> ");
    let mut state = ListState::default().with_selected(Some(visible_selected));
    f.render_widget(Clear, popup);
    f.render_stateful_widget(list, popup, &mut state);
}

pub(super) fn visible_window(total: usize, selected: usize, max_visible: usize) -> (usize, usize) {
    if total <= max_visible {
        return (0, total);
    }

    let half = max_visible / 2;
    let mut start = selected.saturating_sub(half);
    if start.saturating_add(max_visible) > total {
        start = total.saturating_sub(max_visible);
    }
    (start, start.saturating_add(max_visible))
}

fn completion_item_label(item: &crate::domain::tag_completion::TagCompletionSuggestion) -> String {
    let suffix = if item.has_children { "/" } else { "" };
    format!("{}{}", item.label, suffix)
}

pub(super) fn popup_area(bounds: Rect, cursor_pos: (u16, u16), width: u16, height: u16) -> Rect {
    let width = width.min(bounds.width.max(1));
    let height = height.min(bounds.height.max(1));
    let right = bounds.x.saturating_add(bounds.width);
    let bottom = bounds.y.saturating_add(bounds.height);

    let x = if cursor_pos.0.saturating_add(1).saturating_add(width) <= right {
        cursor_pos.0.saturating_add(1)
    } else {
        right.saturating_sub(width)
    }
    .max(bounds.x);

    let below_y = cursor_pos.1.saturating_add(1);
    let y = if below_y.saturating_add(height) <= bottom {
        below_y
    } else {
        cursor_pos
            .1
            .saturating_add(1)
            .saturating_sub(height)
            .max(bounds.y)
    };

    Rect::new(x, y, width, height)
}
