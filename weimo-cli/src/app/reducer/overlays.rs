use anyhow::Result;

use super::super::App;

impl App {
    pub(super) fn toggle_help_overlay(&mut self) {
        self.close_command_dock();
        self.state.global.overlays.toggle_help();
    }

    pub(super) fn close_help_overlay(&mut self) {
        self.state.global.overlays.close_help();
    }

    pub(super) fn open_tag_picker_overlay(&mut self) {
        self.close_command_dock();
        self.state.global.overlays.open_tag_picker();
    }

    pub(super) fn close_tag_picker_overlay(&mut self) {
        self.restore_tag_highlight_to_selected();
        self.state.global.overlays.close_tag_picker();
    }

    pub(super) fn handle_select_tag_action(&mut self) -> Result<()> {
        if self.sidebar_effective_visible() {
            self.state.global.overlays.close_tag_picker();
            self.focus_sidebar();
        } else {
            self.dispatch([super::super::Action::OpenTagPicker])?;
        }
        Ok(())
    }

    pub(super) fn activate_selected_tag_from_picker(&mut self) -> Result<()> {
        self.select_tag()?;
        self.state.global.overlays.close_tag_picker();
        self.focus_memo_list();
        Ok(())
    }

    pub(super) fn scroll_help_overlay_by(&mut self, delta: i32) {
        if let Some(help) = self.state.global.overlays.help_mut() {
            let max = if help.max_scroll == 0 {
                u16::MAX
            } else {
                help.max_scroll
            } as i32;
            let current = help.scroll as i32;
            let next = (current + delta).clamp(0, max);
            help.scroll = next as u16;
        }
    }

    pub(super) fn scroll_help_overlay_to_top(&mut self) {
        if let Some(help) = self.state.global.overlays.help_mut() {
            help.scroll = 0;
        }
    }

    pub(super) fn scroll_help_overlay_to_bottom(&mut self) {
        if let Some(help) = self.state.global.overlays.help_mut() {
            help.scroll = if help.max_scroll == 0 {
                u16::MAX
            } else {
                help.max_scroll
            };
        }
    }

    pub(super) fn confirm_overlay_yes(&mut self) -> Result<()> {
        let Some(confirm) = self.state.global.overlays.take_confirm() else {
            return Ok(());
        };
        match confirm {
            super::super::Confirm::DeleteMemo { id } => self.delete_memo_by_id(id)?,
            super::super::Confirm::DiscardEditor => self.discard_editor(),
        }
        Ok(())
    }

    pub(super) fn confirm_overlay_no(&mut self) {
        self.state.global.overlays.clear_confirm();
    }
}
