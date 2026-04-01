use anyhow::Result;

use crate::application::{CommandResult, Effect};

use super::App;

impl App {
    pub(crate) fn apply_command_result(&mut self, result: CommandResult) -> Result<()> {
        if result.token().epoch != self.command_epoch {
            return Ok(());
        }

        match result {
            CommandResult::AutoLogin { result, .. } => self.handle_auto_login_result(result),
            CommandResult::Login { result, .. } => self.handle_login_result(result),
            CommandResult::Register { result, .. } => self.handle_register_result(result),
            CommandResult::RefreshAll {
                keep_selected,
                result,
                ..
            } => self.handle_refresh_all_result(keep_selected, result),
            CommandResult::LoadMemoList { reason, result, .. } => {
                self.handle_load_memo_list_result(reason, result)
            }
            CommandResult::LoadNextPage { result, .. } => self.handle_load_next_page_result(result),
            CommandResult::LoadMemo { id, result, .. } => self.handle_load_memo_result(id, result),
            CommandResult::CreateMemo { result, .. } => self.handle_create_memo_result(result),
            CommandResult::UpdateMemo {
                id, info, result, ..
            } => self.handle_update_memo_result(id, info, result),
            CommandResult::DeleteMemo { id, result, .. } => {
                self.handle_delete_memo_result(id, result)
            }
            CommandResult::ClearSession { .. } => {}
        }
        Ok(())
    }

    pub fn refresh_all(&mut self) -> Result<()> {
        self.bump_command_epoch();
        self.enqueue(Effect::RefreshAll);
        Ok(())
    }

    pub(crate) fn set_status_err<E: std::fmt::Display>(&mut self, ctx: &str, e: E) {
        self.set_status_error(format!("{}: {}", ctx, e));
    }
}
