use ratatui::buffer::Cell;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::UnicodeWidthChar;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StylePatch {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub add_modifier: Modifier,
    pub sub_modifier: Modifier,
}

impl StylePatch {
    pub fn apply(self, base: Style) -> Style {
        let mut out = base;
        if self.fg.is_some() {
            out.fg = self.fg;
        }
        if self.bg.is_some() {
            out.bg = self.bg;
        }
        out.add_modifier |= self.add_modifier;
        out.sub_modifier |= self.sub_modifier;
        out
    }
}

impl From<Style> for StylePatch {
    fn from(style: Style) -> Self {
        Self {
            fg: style.fg,
            bg: style.bg,
            add_modifier: style.add_modifier,
            sub_modifier: style.sub_modifier,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyledSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub patch: StylePatch,
}

pub fn patch_cell(cell: &mut Cell, patch: StylePatch) {
    let cur = cell.style();
    cell.set_style(patch.apply(cur));
}

pub fn apply_ranges_to_segment(
    buf: &mut ratatui::buffer::Buffer,
    x0: u16,
    y: u16,
    seg: &str,
    seg_start_byte: usize,
    ranges: &[(usize, usize)],
    patch: StylePatch,
) {
    if seg.is_empty() || ranges.is_empty() {
        return;
    }

    let mut range_idx = 0usize;
    while range_idx < ranges.len() && ranges[range_idx].1 <= seg_start_byte {
        range_idx += 1;
    }

    let mut xoff: u16 = 0;
    for (rel_byte, ch) in seg.char_indices() {
        let ch_abs_start = seg_start_byte + rel_byte;
        let ch_abs_end = ch_abs_start + ch.len_utf8();
        let w = UnicodeWidthChar::width(ch).unwrap_or(0) as u16;
        let w = w.max(1);

        while range_idx < ranges.len() && ranges[range_idx].1 <= ch_abs_start {
            range_idx += 1;
        }

        if range_idx < ranges.len()
            && ranges[range_idx].0 < ch_abs_end
            && ranges[range_idx].1 > ch_abs_start
        {
            for dx in 0..w {
                if let Some(cell) = buf.cell_mut((x0 + xoff + dx, y)) {
                    patch_cell(cell, patch);
                }
            }
        }
        xoff = xoff.saturating_add(w);
    }
}

pub fn apply_spans_to_segment(
    buf: &mut ratatui::buffer::Buffer,
    x0: u16,
    y: u16,
    seg: &str,
    seg_start_byte: usize,
    spans: &[StyledSpan],
) {
    if seg.is_empty() || spans.is_empty() {
        return;
    }

    let mut span_idx = 0usize;
    while span_idx < spans.len() && spans[span_idx].end_byte <= seg_start_byte {
        span_idx += 1;
    }

    let mut xoff: u16 = 0;
    for (rel_byte, ch) in seg.char_indices() {
        let ch_abs_start = seg_start_byte + rel_byte;
        let ch_abs_end = ch_abs_start + ch.len_utf8();
        let w = UnicodeWidthChar::width(ch).unwrap_or(0) as u16;
        let w = w.max(1);

        while span_idx < spans.len() && spans[span_idx].end_byte <= ch_abs_start {
            span_idx += 1;
        }

        if span_idx < spans.len()
            && spans[span_idx].start_byte < ch_abs_end
            && spans[span_idx].end_byte > ch_abs_start
        {
            let patch = spans[span_idx].patch;
            for dx in 0..w {
                if let Some(cell) = buf.cell_mut((x0 + xoff + dx, y)) {
                    patch_cell(cell, patch);
                }
            }
        }
        xoff = xoff.saturating_add(w);
    }
}

pub fn apply_find_to_segment(
    buf: &mut ratatui::buffer::Buffer,
    x0: u16,
    y: u16,
    seg: &str,
    target: char,
    patch: StylePatch,
) {
    if seg.is_empty() {
        return;
    }

    let mut xoff: u16 = 0;
    for ch in seg.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0) as u16;
        let w = w.max(1);
        if ch == target {
            for dx in 0..w {
                if let Some(cell) = buf.cell_mut((x0 + xoff + dx, y)) {
                    patch_cell(cell, patch);
                }
            }
        }
        xoff = xoff.saturating_add(w);
    }
}
