use anyhow::Result;

use crate::application::RenderFeedback;

use super::super::{App, EditorPresentation, Focus, PreviewPresentation};

impl App {
    pub(crate) fn apply_render_feedback(&mut self, feedback: RenderFeedback) -> Result<()> {
        if let Some(visible_rows) = feedback.memo_list_visible_rows {
            self.layout.main.memo_list_visible_rows = visible_rows;
        }
        if let Some(sidebar_allowed) = feedback.sidebar_allowed_by_width {
            self.layout.main.sidebar_allowed_by_width = sidebar_allowed;
            if !sidebar_allowed && self.state.main.focus == Focus::Sidebar {
                self.focus_memo_list();
            }
        }
        if let Some(preview_allowed) = feedback.preview_dock_allowed_by_width {
            self.layout.main.preview_dock_allowed_by_width = preview_allowed;
            if self.preview_is_visible()
                && self.state.main.preview.presentation != PreviewPresentation::Fullscreen
            {
                self.state.main.preview.presentation = if preview_allowed {
                    PreviewPresentation::Docked
                } else {
                    PreviewPresentation::Overlay
                };
            }
        }
        if let Some(editor_allowed) = feedback.editor_overlay_allowed_by_width {
            self.layout.main.editor_overlay_allowed_by_width = editor_allowed;
            if !editor_allowed && self.state.editor.presentation == EditorPresentation::Overlay {
                self.state.editor.presentation = EditorPresentation::Fullscreen;
            }
        }
        if let Some(max_scroll) = feedback.help_max_scroll
            && let Some(help) = self.state.global.overlays.help_mut()
        {
            help.max_scroll = max_scroll;
            help.scroll = help.scroll.min(max_scroll);
        }
        if let Some(max_scroll) = feedback.memo_preview_max_scroll {
            self.state.main.preview.max_scroll = max_scroll;
            self.state.main.preview.scroll = self.state.main.preview.scroll.min(max_scroll);
        }
        Ok(())
    }
}
