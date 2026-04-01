use super::super::{App, Focus, PreviewPresentation};

impl App {
    pub(crate) fn restore_tag_highlight_to_selected(&mut self) {
        crate::ui::adapter::tag_tree::restore_highlight_to_selected_tag(
            &mut self.ui,
            &self.state.main.selected_tag,
        );
    }

    pub(crate) fn focus_memo_list(&mut self) {
        self.state.main.focus = Focus::MemoList;
    }

    pub(crate) fn focus_sidebar(&mut self) {
        self.set_main_focus(Focus::Sidebar);
    }

    pub(super) fn sidebar_effective_visible(&self) -> bool {
        self.state.main.sidebar_visible && self.layout.main.sidebar_allowed_by_width
    }

    pub(super) fn toggle_sidebar(&mut self) {
        self.state.main.sidebar_visible = !self.state.main.sidebar_visible;
        if self.sidebar_effective_visible() {
            self.focus_sidebar();
        } else if self.state.main.focus == Focus::Sidebar {
            self.focus_memo_list();
        }
    }

    pub(super) fn set_main_focus(&mut self, focus: Focus) {
        if focus == Focus::Sidebar && !self.sidebar_effective_visible() {
            return;
        }
        if focus == Focus::Preview
            && self.state.main.preview.presentation != PreviewPresentation::Docked
        {
            return;
        }
        self.state.main.focus = focus;
    }
}
