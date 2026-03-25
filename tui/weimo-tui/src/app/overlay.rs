use crate::model::MemoId;

use super::{Confirm, palette::PaletteState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoPreviewOverlay {
    pub memo_id: MemoId,
    pub scroll: u16,
    pub fullscreen: bool,
    pub max_scroll: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpOverlay {
    pub scroll: u16,
    pub max_scroll: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TagPickerOverlay;

pub enum Overlay {
    Help(HelpOverlay),
    TagPicker(TagPickerOverlay),
    Confirm(Confirm),
    Palette(PaletteState),
    MemoPreview(MemoPreviewOverlay),
}

impl std::fmt::Debug for Overlay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Overlay::Help(h) => write!(f, "Overlay::Help({:?})", h),
            Overlay::TagPicker(_) => write!(f, "Overlay::TagPicker"),
            Overlay::Confirm(c) => write!(f, "Overlay::Confirm({:?})", c),
            Overlay::Palette(_) => write!(f, "Overlay::Palette"),
            Overlay::MemoPreview(m) => write!(f, "Overlay::MemoPreview({:?})", m),
        }
    }
}

#[derive(Debug, Default)]
pub struct OverlayStack {
    stack: Vec<Overlay>,
}

impl OverlayStack {
    pub fn is_active(&self) -> bool {
        !self.stack.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Overlay> {
        self.stack.iter()
    }

    pub fn top(&self) -> Option<&Overlay> {
        self.stack.last()
    }

    pub fn top_non_help(&self) -> Option<&Overlay> {
        self.stack
            .iter()
            .rev()
            .find(|o| !matches!(o, Overlay::Help(_)))
    }

    pub fn has_palette(&self) -> bool {
        self.stack.iter().any(|o| matches!(o, Overlay::Palette(_)))
    }

    pub fn has_tag_picker(&self) -> bool {
        self.stack
            .iter()
            .any(|o| matches!(o, Overlay::TagPicker(_)))
    }

    #[cfg(test)]
    pub fn has_confirm(&self) -> bool {
        self.stack.iter().any(|o| matches!(o, Overlay::Confirm(_)))
    }

    pub fn has_memo_preview(&self) -> bool {
        self.stack
            .iter()
            .any(|o| matches!(o, Overlay::MemoPreview(_)))
    }

    pub fn palette_mut(&mut self) -> Option<&mut PaletteState> {
        self.stack.iter_mut().rev().find_map(|o| match o {
            Overlay::Palette(p) => Some(p),
            _ => None,
        })
    }

    pub fn memo_preview_mut(&mut self) -> Option<&mut MemoPreviewOverlay> {
        self.stack.iter_mut().rev().find_map(|o| match o {
            Overlay::MemoPreview(p) => Some(p),
            _ => None,
        })
    }

    pub fn memo_preview(&self) -> Option<&MemoPreviewOverlay> {
        self.stack.iter().rev().find_map(|o| match o {
            Overlay::MemoPreview(p) => Some(p),
            _ => None,
        })
    }

    pub fn help_mut(&mut self) -> Option<&mut HelpOverlay> {
        self.stack.iter_mut().rev().find_map(|o| match o {
            Overlay::Help(h) => Some(h),
            _ => None,
        })
    }

    pub fn push_help(&mut self) {
        self.stack.push(Overlay::Help(HelpOverlay {
            scroll: 0,
            max_scroll: 0,
        }));
    }

    pub fn toggle_help(&mut self) {
        if let Some(pos) = self
            .stack
            .iter()
            .rposition(|o| matches!(o, Overlay::Help(_)))
        {
            self.stack.remove(pos);
        } else {
            self.push_help();
        }
    }

    pub fn close_help(&mut self) {
        if let Some(pos) = self
            .stack
            .iter()
            .rposition(|o| matches!(o, Overlay::Help(_)))
        {
            self.stack.remove(pos);
        }
    }

    pub fn open_tag_picker(&mut self) {
        self.close_help();
        self.clear_confirm();
        if !self.has_tag_picker() {
            self.stack.push(Overlay::TagPicker(TagPickerOverlay));
        }
    }

    pub fn close_tag_picker(&mut self) {
        if let Some(pos) = self
            .stack
            .iter()
            .rposition(|o| matches!(o, Overlay::TagPicker(_)))
        {
            self.stack.remove(pos);
        }
    }

    pub fn push_confirm(&mut self, confirm: Confirm) {
        self.stack.push(Overlay::Confirm(confirm));
    }

    pub fn clear_confirm(&mut self) {
        if let Some(pos) = self
            .stack
            .iter()
            .rposition(|o| matches!(o, Overlay::Confirm(_)))
        {
            self.stack.remove(pos);
        }
    }

    pub fn take_confirm(&mut self) -> Option<Confirm> {
        let pos = self
            .stack
            .iter()
            .rposition(|o| matches!(o, Overlay::Confirm(_)))?;
        match self.stack.remove(pos) {
            Overlay::Confirm(c) => Some(c),
            _ => None,
        }
    }

    pub fn open_palette(&mut self, p: PaletteState) {
        self.close_help();
        self.clear_confirm();
        self.stack.push(Overlay::Palette(p));
    }

    pub fn close_palette(&mut self) {
        if let Some(pos) = self
            .stack
            .iter()
            .rposition(|o| matches!(o, Overlay::Palette(_)))
        {
            self.stack.remove(pos);
        }
    }

    pub fn open_memo_preview(&mut self, memo_id: MemoId) {
        self.stack.push(Overlay::MemoPreview(MemoPreviewOverlay {
            memo_id,
            scroll: 0,
            fullscreen: false,
            max_scroll: 0,
        }));
    }

    pub fn close_memo_preview(&mut self) {
        if let Some(pos) = self
            .stack
            .iter()
            .rposition(|o| matches!(o, Overlay::MemoPreview(_)))
        {
            self.stack.remove(pos);
        }
    }
}
