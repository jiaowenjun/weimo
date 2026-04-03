#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InteractionSection {
    pub(crate) title: &'static str,
    pub(crate) items: Vec<InteractionItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InteractionItem {
    pub(crate) keys: String,
    pub(crate) help_desc: Option<&'static str>,
    pub(super) dock_hint: Option<DockHint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DockHintRole {
    Exit,
    Navigation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DockHint {
    pub(super) role: DockHintRole,
    pub(super) desc: &'static str,
    pub(super) order: u8,
}

impl InteractionItem {
    pub(super) fn new(keys: impl Into<String>, help_desc: &'static str) -> Self {
        Self {
            keys: keys.into(),
            help_desc: Some(help_desc),
            dock_hint: None,
        }
    }

    pub(super) fn dock_only(
        keys: impl Into<String>,
        role: DockHintRole,
        dock_desc: &'static str,
        order: u8,
    ) -> Self {
        Self {
            keys: keys.into(),
            help_desc: None,
            dock_hint: Some(DockHint {
                role,
                desc: dock_desc,
                order,
            }),
        }
    }

    pub(super) fn with_dock_hint(
        mut self,
        role: DockHintRole,
        dock_desc: &'static str,
        order: u8,
    ) -> Self {
        self.dock_hint = Some(DockHint {
            role,
            desc: dock_desc,
            order,
        });
        self
    }
}
