use crate::app::{App, Confirm};

use super::HelpContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HelpVm {
    pub context: HelpContext,
}

impl HelpVm {
    pub fn new(app: &App) -> Self {
        Self {
            context: crate::ui::interaction::help_context(app),
        }
    }
}

pub(crate) struct ConfirmVm {
    pub confirm: Confirm,
}

impl ConfirmVm {
    pub fn new(confirm: Confirm) -> Self {
        Self { confirm }
    }
}
