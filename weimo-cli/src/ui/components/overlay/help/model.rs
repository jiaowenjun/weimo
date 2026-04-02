#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HelpItem {
    pub(super) keys: String,
    pub(super) desc_lines: Vec<HelpDescLine>,
}

impl HelpItem {
    pub(super) fn new(keys: impl Into<String>, desc: &str) -> Self {
        Self {
            keys: keys.into(),
            desc_lines: help_desc_lines_from_raw(desc),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HelpDescLine {
    pub(super) text: String,
    pub(super) dim: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HelpSection {
    pub(super) title: &'static str,
    pub(super) items: Vec<HelpItem>,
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
        .map(|(index, segment)| HelpDescLine {
            text: segment.trim().to_string(),
            dim: index != 0,
        })
        .collect()
}
