//! Command palette placement on the terminal. Hosts may use [`palette_rect`] with
//! `ratatui_expanded_clear::ExpandedClear` before rendering [`crate::tui::ratatui_command_palette::CommandPalette`].

use ratatui::layout::{Constraint, Layout, Rect};

/// Returns the rectangle used by [`crate::tui::ratatui_command_palette::CommandPalette`] for the popup (70% × 30% of `parent`).
///
/// Keep this in sync with `CommandPalette` rendering so expanded clears match the real panel.
pub fn palette_rect(parent: Rect) -> Rect {
    centered_rect(70, 30, parent)
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(r)[1];

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(popup)[1]
}

#[cfg(test)]
mod tests {
    use super::palette_rect;
    use ratatui::layout::Rect;

    #[test]
    fn palette_rect_100x100_golden() {
        let parent = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 100,
        };
        assert_eq!(
            palette_rect(parent),
            Rect {
                x: 15,
                y: 35,
                width: 70,
                height: 30,
            }
        );
    }

    #[test]
    fn palette_rect_80x40_golden() {
        let parent = Rect {
            x: 2,
            y: 3,
            width: 80,
            height: 40,
        };
        assert_eq!(
            palette_rect(parent),
            Rect {
                x: 14,
                y: 17,
                width: 56,
                height: 12,
            }
        );
    }
}
