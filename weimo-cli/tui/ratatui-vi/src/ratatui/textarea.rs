use std::borrow::Cow;
use std::time::{Duration, Instant};

use super::overlay::{
    StylePatch, apply_find_to_segment, apply_ranges_to_segment, apply_spans_to_segment, patch_cell,
};
use super::{
    HighlightPattern, HighlightPerLine, HighlightQuery, HighlightScope, find_highlight_matches,
};
use crate::tui::ratatui_vi::selection::Selection;
use crate::tui::ratatui_vi::util::utf8::byte_index_at_char;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, StatefulWidget, Widget},
};
use regex::Regex;
use unicode_width::UnicodeWidthChar;

pub trait TextView {
    fn lines(&self) -> &[String];
    fn cursor(&self) -> (usize, usize);
    fn selection(&self) -> Option<Selection> {
        None
    }
    fn content_revision(&self) -> u64 {
        0
    }
    fn highlight_regex(&self, _pattern: &str) -> Option<Regex> {
        None
    }
    fn search_pattern(&self) -> Option<&str> {
        None
    }
    fn highlight_query(&self) -> Option<HighlightQuery<'_>> {
        self.search_pattern().map(|pat| HighlightQuery {
            pattern: HighlightPattern::Literal(Cow::Borrowed(pat)),
            scope: HighlightScope::AllLines,
            per_line: HighlightPerLine::All,
        })
    }
    fn find_target(&self) -> Option<char> {
        None
    }
    fn syntax_spans(&self, _out: &mut Vec<super::StyledSpan>, _line_idx: usize) {}
}

impl TextView for crate::tui::ratatui_vi::core::TextBuffer {
    fn lines(&self) -> &[String] {
        self.lines()
    }

    fn cursor(&self) -> (usize, usize) {
        self.cursor()
    }

    fn content_revision(&self) -> u64 {
        self.revision()
    }
}

impl TextView for crate::tui::ratatui_vi::vi::ViEditor {
    fn lines(&self) -> &[String] {
        self.buffer().lines()
    }

    fn cursor(&self) -> (usize, usize) {
        self.buffer().cursor()
    }

    fn selection(&self) -> Option<Selection> {
        self.visual_selection()
    }

    fn content_revision(&self) -> u64 {
        self.buffer().revision()
    }

    fn search_pattern(&self) -> Option<&str> {
        self.search_pattern_for_highlight()
    }

    fn highlight_query(&self) -> Option<HighlightQuery<'_>> {
        if self.mode() == crate::tui::ratatui_vi::vi::ViMode::Cmdline && self.cmdline_prefix() == Some(':') {
            let raw = self.cmdline().trim();
            let spec = crate::tui::ratatui_vi::substitute::parse_substitute_command_partial(raw)?;
            if spec.pattern.is_empty() {
                return None;
            }
            let (cursor_row, _) = self.buffer().cursor();
            let scope = match spec.range {
                crate::tui::ratatui_vi::substitute::SubstituteRange::WholeFile => HighlightScope::AllLines,
                crate::tui::ratatui_vi::substitute::SubstituteRange::CurrentLine => {
                    HighlightScope::SingleLine(cursor_row)
                }
            };
            let per_line = if spec.global {
                HighlightPerLine::All
            } else {
                HighlightPerLine::First
            };
            return Some(HighlightQuery {
                pattern: HighlightPattern::Regex(Cow::Owned(spec.pattern)),
                scope,
                per_line,
            });
        }
        self.search_pattern().map(|pat| HighlightQuery {
            pattern: HighlightPattern::Literal(Cow::Borrowed(pat)),
            scope: HighlightScope::AllLines,
            per_line: HighlightPerLine::All,
        })
    }

    fn find_target(&self) -> Option<char> {
        self.last_find_target()
    }
}

pub struct CursorBlink {
    period: Duration,
}

impl Default for CursorBlink {
    fn default() -> Self {
        Self {
            period: Duration::from_millis(1000),
        }
    }
}

impl CursorBlink {
    pub fn new(period: Duration) -> Self {
        Self { period }
    }

    pub fn visible(&self, last_input_at: Instant, now: Instant) -> bool {
        now.duration_since(last_input_at).as_millis() % (self.period.as_millis().max(1))
            < self.period.as_millis() / 2
    }
}

#[derive(Clone)]
pub struct Textarea<'a, V: TextView + ?Sized> {
    view: &'a V,
    block: Option<Block<'a>>,
    style: Style,
    line_number_style: Style,
    cursor_style: Style,
    selection_style: Style,
    search_match_style: Style,
    find_match_style: Style,
    cursor_visible: bool,
    line_numbers: bool,
}

impl<'a, V: TextView + ?Sized> Textarea<'a, V> {
    pub fn new(view: &'a V) -> Self {
        Self {
            view,
            block: None,
            style: Style::default(),
            line_number_style: Style::default(),
            cursor_style: Style::default().add_modifier(Modifier::REVERSED),
            selection_style: Style::default().bg(Color::Blue),
            search_match_style: Style::default().bg(Color::DarkGray),
            find_match_style: Style::default().add_modifier(Modifier::UNDERLINED),
            cursor_visible: true,
            line_numbers: true,
        }
    }

    pub fn cursor_position(&self, area: Rect) -> Option<(u16, u16)> {
        if area.width == 0 || area.height == 0 {
            return None;
        }

        let inner = if let Some(block) = &self.block {
            block.inner(area)
        } else {
            area
        };

        let layout = compute_layout(self.view, inner, self.line_numbers)?;
        Some((
            layout.inner.x + layout.gutter_width + layout.cursor_xoff,
            layout.inner.y + layout.cursor_y,
        ))
    }

    pub fn cursor_position_with_cache(
        &self,
        area: Rect,
        cache: &mut TextareaCache,
    ) -> Option<(u16, u16)> {
        if area.width == 0 || area.height == 0 {
            return None;
        }

        let inner = if let Some(block) = &self.block {
            block.inner(area)
        } else {
            area
        };

        let layout = compute_layout_cached(self.view, inner, self.line_numbers, cache)?;
        Some((
            layout.inner.x + layout.gutter_width + layout.cursor_xoff,
            layout.inner.y + layout.cursor_y,
        ))
    }

    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn line_number_style(mut self, style: Style) -> Self {
        self.line_number_style = style;
        self
    }

    pub fn cursor_style(mut self, style: Style) -> Self {
        self.cursor_style = style;
        self
    }

    pub fn selection_style(mut self, style: Style) -> Self {
        self.selection_style = style;
        self
    }

    pub fn search_match_style(mut self, style: Style) -> Self {
        self.search_match_style = style;
        self
    }

    pub fn find_match_style(mut self, style: Style) -> Self {
        self.find_match_style = style;
        self
    }

    pub fn cursor_visible(mut self, visible: bool) -> Self {
        self.cursor_visible = visible;
        self
    }

    pub fn line_numbers(mut self, enabled: bool) -> Self {
        self.line_numbers = enabled;
        self
    }
}

impl<V: TextView + ?Sized> Widget for Textarea<'_, V> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let inner = if let Some(block) = self.block {
            let inner = block.inner(area);
            Widget::render(block, area, buf);
            inner
        } else {
            area
        };

        let Some(layout) = compute_layout(self.view, inner, self.line_numbers) else {
            return;
        };
        let lines = self.view.lines();
        let (cursor_row, _) = self.view.cursor();
        let selection = self.view.selection();
        let selection_patch = StylePatch::from(self.selection_style);
        let search_patch = StylePatch::from(self.search_match_style);
        let find_patch = StylePatch::from(self.find_match_style);
        let cursor_patch = StylePatch::from(self.cursor_style);
        let mut highlight_query = self.view.highlight_query();
        let mut highlight_re: Option<Regex> = None;
        if let Some(q) = highlight_query.as_ref() {
            let pat = match &q.pattern {
                HighlightPattern::Literal(pat) => pat.as_ref(),
                HighlightPattern::Regex(pat) => pat.as_ref(),
            };
            if pat.is_empty() {
                highlight_query = None;
            } else if let HighlightPattern::Regex(pat) = &q.pattern {
                highlight_re = Regex::new(pat.as_ref()).ok();
                if highlight_re.is_none() {
                    highlight_query = None;
                }
            }
        }
        let find_target = self.view.find_target();
        let inner = layout.inner;

        let mut cached_syntax_line_idx = usize::MAX;
        let mut cached_syntax_spans: Vec<super::StyledSpan> = Vec::new();
        let mut cached_search_line_idx = usize::MAX;
        let mut cached_search_matches: Vec<(usize, usize)> = Vec::new();

        for y in 0..inner.height {
            let visual_idx = layout.start_row + y as usize;
            let row_area_y = inner.y + y;

            for x in 0..inner.width {
                if let Some(cell) = buf.cell_mut((inner.x + x, row_area_y)) {
                    cell.set_symbol(" ");
                    cell.set_style(self.style);
                }
            }

            let Some(vrow) = layout.visual_rows.get(visual_idx) else {
                continue;
            };

            if layout.gutter_width > 0 {
                let gutter_x = inner.x;
                if vrow.is_first_segment {
                    let n = (vrow.line_idx + 1).to_string();
                    let n = format!("{:>width$}", n, width = layout.digits as usize);
                    let s = format!("{} ", n);
                    buf.set_string(gutter_x, row_area_y, s, self.line_number_style);
                } else {
                    let s = " ".repeat(layout.gutter_width as usize);
                    buf.set_string(gutter_x, row_area_y, s, self.line_number_style);
                }
            }

            let line = lines.get(vrow.line_idx).map(|s| s.as_str()).unwrap_or("");
            let start = vrow.start.min(line.len());
            let end = vrow.end.min(line.len());
            let seg = &line[start..end];
            buf.set_string(inner.x + layout.gutter_width, row_area_y, seg, self.style);

            if cached_syntax_line_idx != vrow.line_idx {
                cached_syntax_spans.clear();
                self.view
                    .syntax_spans(&mut cached_syntax_spans, vrow.line_idx);
                cached_syntax_line_idx = vrow.line_idx;
            }
            apply_spans_to_segment(
                buf,
                inner.x + layout.gutter_width,
                row_area_y,
                seg,
                start,
                &cached_syntax_spans,
            );

            if let Some(sel) = selection {
                match sel {
                    Selection::Linewise { start_row, end_row } => {
                        if vrow.line_idx >= start_row && vrow.line_idx <= end_row {
                            for x in layout.gutter_width..inner.width {
                                if let Some(cell) = buf.cell_mut((inner.x + x, row_area_y)) {
                                    patch_cell(cell, selection_patch);
                                }
                            }
                        }
                    }
                    Selection::Charwise { start: a, end: b } => {
                        let (start_pos, end_pos) = if (a.row, a.col_byte) <= (b.row, b.col_byte) {
                            (a, b)
                        } else {
                            (b, a)
                        };
                        if vrow.line_idx >= start_pos.row && vrow.line_idx <= end_pos.row {
                            let abs_start = if vrow.line_idx == start_pos.row {
                                start_pos.col_byte
                            } else {
                                0
                            };
                            let abs_end = if vrow.line_idx == end_pos.row {
                                end_pos.col_byte
                            } else {
                                line.len()
                            };
                            let abs_start = abs_start.min(line.len());
                            let abs_end = abs_end.min(line.len());
                            if abs_start < abs_end {
                                let matches = [(abs_start, abs_end)];
                                apply_ranges_to_segment(
                                    buf,
                                    inner.x + layout.gutter_width,
                                    row_area_y,
                                    seg,
                                    start,
                                    &matches,
                                    selection_patch,
                                );
                            }
                        }
                    }
                    Selection::Blockwise { .. } => {}
                }
            }

            if let Some(q) = highlight_query.as_ref() {
                let should_highlight = match q.scope {
                    HighlightScope::AllLines => true,
                    HighlightScope::SingleLine(row) => vrow.line_idx == row,
                };
                if should_highlight {
                    if cached_search_line_idx != vrow.line_idx {
                        cached_search_matches =
                            find_highlight_matches(line, q, highlight_re.as_ref());
                        cached_search_line_idx = vrow.line_idx;
                    }
                    apply_ranges_to_segment(
                        buf,
                        inner.x + layout.gutter_width,
                        row_area_y,
                        seg,
                        start,
                        &cached_search_matches,
                        search_patch,
                    );
                }
            }

            if let Some(target) = find_target
                && vrow.line_idx == cursor_row
            {
                apply_find_to_segment(
                    buf,
                    inner.x + layout.gutter_width,
                    row_area_y,
                    seg,
                    target,
                    find_patch,
                );
            }
        }

        if !self.cursor_visible {
            return;
        }

        let x = inner.x + layout.gutter_width + layout.cursor_xoff;
        let y = inner.y + layout.cursor_y;
        if let Some(cell) = buf.cell_mut((x, y)) {
            patch_cell(cell, cursor_patch);
        }
    }
}

impl<V: TextView + ?Sized> StatefulWidget for Textarea<'_, V> {
    type State = TextareaCache;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let inner = if let Some(block) = self.block {
            let inner = block.inner(area);
            Widget::render(block, area, buf);
            inner
        } else {
            area
        };

        let mut highlight_query = self.view.highlight_query();
        let mut highlight_re: Option<Regex> = None;
        if let Some(q) = highlight_query.as_ref() {
            let pat = match &q.pattern {
                HighlightPattern::Literal(pat) => pat.as_ref(),
                HighlightPattern::Regex(pat) => pat.as_ref(),
            };
            if pat.is_empty() {
                highlight_query = None;
            } else if let HighlightPattern::Regex(pat) = &q.pattern {
                highlight_re = state.compiled_highlight_regex(pat.as_ref());
                if highlight_re.is_none() {
                    highlight_query = None;
                }
            }
        }
        let Some(layout) = compute_layout_cached(self.view, inner, self.line_numbers, state) else {
            return;
        };
        let lines = self.view.lines();
        let (cursor_row, _) = self.view.cursor();
        let selection = self.view.selection();
        let selection_patch = StylePatch::from(self.selection_style);
        let search_patch = StylePatch::from(self.search_match_style);
        let find_patch = StylePatch::from(self.find_match_style);
        let cursor_patch = StylePatch::from(self.cursor_style);
        let find_target = self.view.find_target();
        let inner = layout.inner;

        let mut cached_syntax_line_idx = usize::MAX;
        let mut cached_syntax_spans: Vec<super::StyledSpan> = Vec::new();
        let mut cached_search_line_idx = usize::MAX;
        let mut cached_search_matches: Vec<(usize, usize)> = Vec::new();

        for y in 0..inner.height {
            let visual_idx = layout.start_row + y as usize;
            let row_area_y = inner.y + y;

            for x in 0..inner.width {
                if let Some(cell) = buf.cell_mut((inner.x + x, row_area_y)) {
                    cell.set_symbol(" ");
                    cell.set_style(self.style);
                }
            }

            let Some(vrow) = layout.visual_rows.get(visual_idx) else {
                continue;
            };

            if layout.gutter_width > 0 {
                let gutter_x = inner.x;
                if vrow.is_first_segment {
                    let n = (vrow.line_idx + 1).to_string();
                    let n = format!("{:>width$}", n, width = layout.digits as usize);
                    let s = format!("{} ", n);
                    buf.set_string(gutter_x, row_area_y, s, self.line_number_style);
                } else {
                    let s = " ".repeat(layout.gutter_width as usize);
                    buf.set_string(gutter_x, row_area_y, s, self.line_number_style);
                }
            }

            let line = lines.get(vrow.line_idx).map(|s| s.as_str()).unwrap_or("");
            let start = vrow.start.min(line.len());
            let end = vrow.end.min(line.len());
            let seg = &line[start..end];
            buf.set_string(inner.x + layout.gutter_width, row_area_y, seg, self.style);

            if cached_syntax_line_idx != vrow.line_idx {
                cached_syntax_spans.clear();
                self.view
                    .syntax_spans(&mut cached_syntax_spans, vrow.line_idx);
                cached_syntax_line_idx = vrow.line_idx;
            }
            apply_spans_to_segment(
                buf,
                inner.x + layout.gutter_width,
                row_area_y,
                seg,
                start,
                &cached_syntax_spans,
            );

            if let Some(sel) = selection {
                match sel {
                    Selection::Linewise { start_row, end_row } => {
                        if vrow.line_idx >= start_row && vrow.line_idx <= end_row {
                            for x in layout.gutter_width..inner.width {
                                if let Some(cell) = buf.cell_mut((inner.x + x, row_area_y)) {
                                    patch_cell(cell, selection_patch);
                                }
                            }
                        }
                    }
                    Selection::Charwise { start: a, end: b } => {
                        let (start_pos, end_pos) = if (a.row, a.col_byte) <= (b.row, b.col_byte) {
                            (a, b)
                        } else {
                            (b, a)
                        };
                        if vrow.line_idx >= start_pos.row && vrow.line_idx <= end_pos.row {
                            let abs_start = if vrow.line_idx == start_pos.row {
                                start_pos.col_byte
                            } else {
                                0
                            };
                            let abs_end = if vrow.line_idx == end_pos.row {
                                end_pos.col_byte
                            } else {
                                line.len()
                            };
                            let abs_start = abs_start.min(line.len());
                            let abs_end = abs_end.min(line.len());
                            if abs_start < abs_end {
                                let matches = [(abs_start, abs_end)];
                                apply_ranges_to_segment(
                                    buf,
                                    inner.x + layout.gutter_width,
                                    row_area_y,
                                    seg,
                                    start,
                                    &matches,
                                    selection_patch,
                                );
                            }
                        }
                    }
                    Selection::Blockwise { .. } => {}
                }
            }

            if let Some(q) = highlight_query.as_ref() {
                let should_highlight = match q.scope {
                    HighlightScope::AllLines => true,
                    HighlightScope::SingleLine(row) => vrow.line_idx == row,
                };
                if should_highlight {
                    if cached_search_line_idx != vrow.line_idx {
                        cached_search_matches =
                            find_highlight_matches(line, q, highlight_re.as_ref());
                        cached_search_line_idx = vrow.line_idx;
                    }
                    apply_ranges_to_segment(
                        buf,
                        inner.x + layout.gutter_width,
                        row_area_y,
                        seg,
                        start,
                        &cached_search_matches,
                        search_patch,
                    );
                }
            }

            if let Some(target) = find_target
                && vrow.line_idx == cursor_row
            {
                apply_find_to_segment(
                    buf,
                    inner.x + layout.gutter_width,
                    row_area_y,
                    seg,
                    target,
                    find_patch,
                );
            }
        }

        if !self.cursor_visible {
            return;
        }

        let x = inner.x + layout.gutter_width + layout.cursor_xoff;
        let y = inner.y + layout.cursor_y;
        if let Some(cell) = buf.cell_mut((x, y)) {
            patch_cell(cell, cursor_patch);
        }
    }
}

#[derive(Debug, Clone)]
struct VisualRow {
    line_idx: usize,
    start: usize,
    end: usize,
    is_first_segment: bool,
}

#[derive(Debug, Clone)]
enum RegexCacheEntry {
    Valid { pattern: String, re: Regex },
    Invalid { pattern: String },
}

#[derive(Debug, Default)]
pub struct TextareaCache {
    content_revision: u64,
    content_width: u16,
    line_numbers: bool,
    digits: u16,
    gutter_width: u16,
    visual_rows: Vec<VisualRow>,
    highlight_regex_cache: Option<RegexCacheEntry>,
}

impl TextareaCache {
    fn compiled_highlight_regex(&mut self, pattern: &str) -> Option<Regex> {
        if pattern.is_empty() {
            return None;
        }
        if let Some(entry) = self.highlight_regex_cache.as_ref() {
            match entry {
                RegexCacheEntry::Valid { pattern: p, re } if p == pattern => {
                    return Some(re.clone());
                }
                RegexCacheEntry::Invalid { pattern: p } if p == pattern => return None,
                _ => {}
            }
        }
        match Regex::new(pattern) {
            Ok(re) => {
                self.highlight_regex_cache = Some(RegexCacheEntry::Valid {
                    pattern: pattern.to_string(),
                    re: re.clone(),
                });
                Some(re)
            }
            Err(_) => {
                self.highlight_regex_cache = Some(RegexCacheEntry::Invalid {
                    pattern: pattern.to_string(),
                });
                None
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct TextareaLayoutRef<'a> {
    inner: Rect,
    gutter_width: u16,
    digits: u16,
    visual_rows: &'a [VisualRow],
    start_row: usize,
    cursor_xoff: u16,
    cursor_y: u16,
}

#[derive(Debug, Clone)]
struct TextareaLayout {
    inner: Rect,
    gutter_width: u16,
    digits: u16,
    visual_rows: Vec<VisualRow>,
    start_row: usize,
    cursor_xoff: u16,
    cursor_y: u16,
}

fn compute_layout<V: TextView + ?Sized>(
    view: &V,
    inner: Rect,
    line_numbers: bool,
) -> Option<TextareaLayout> {
    if inner.width == 0 || inner.height == 0 {
        return None;
    }

    let lines = view.lines();
    let total_lines = lines.len().max(1);
    let digits = total_lines.to_string().len() as u16;
    let gutter_width = if line_numbers {
        (digits + 1).min(inner.width)
    } else {
        0
    };
    let content_width = inner.width.saturating_sub(gutter_width).max(1);

    let (cursor_row, cursor_col_char) = view.cursor();
    let cursor_row = cursor_row.min(lines.len().saturating_sub(1));
    let cursor_line = lines.get(cursor_row).map(|s| s.as_str()).unwrap_or("");
    let cursor_col_byte = byte_index_at_char(cursor_line, cursor_col_char);

    let mut visual_rows: Vec<VisualRow> = Vec::new();
    for (row_idx, line) in lines.iter().enumerate() {
        for (i, (start, end)) in wrap_line_bytes(line, content_width).into_iter().enumerate() {
            visual_rows.push(VisualRow {
                line_idx: row_idx,
                start,
                end,
                is_first_segment: i == 0,
            });
        }
    }
    if visual_rows.is_empty() {
        visual_rows.push(VisualRow {
            line_idx: 0,
            start: 0,
            end: 0,
            is_first_segment: true,
        });
    }

    let mut cursor_visual_row = 0usize;
    for (i, row) in visual_rows.iter().enumerate() {
        if row.line_idx != cursor_row {
            continue;
        }
        if (cursor_col_byte >= row.start && cursor_col_byte < row.end)
            || (cursor_col_byte == cursor_line.len() && row.end == cursor_line.len())
        {
            cursor_visual_row = i;
            break;
        }
    }

    let start_row = cursor_visual_row.saturating_sub(inner.height as usize - 1);
    let cursor_y = cursor_visual_row.saturating_sub(start_row) as u16;
    if cursor_y >= inner.height {
        return None;
    }

    let vrow = visual_rows.get(cursor_visual_row)?;
    let seg_start = vrow.start.min(cursor_line.len());
    let seg_end = vrow.end.min(cursor_line.len());
    let cursor_in_row = cursor_col_byte.clamp(seg_start, seg_end);
    let prefix = &cursor_line[seg_start..cursor_in_row];
    let mut cursor_xoff: u16 = 0;
    for ch in prefix.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0) as u16;
        cursor_xoff = cursor_xoff.saturating_add(w.max(1));
    }
    if cursor_xoff >= content_width {
        cursor_xoff = content_width.saturating_sub(1);
    }

    Some(TextareaLayout {
        inner,
        gutter_width,
        digits,
        visual_rows,
        start_row,
        cursor_xoff,
        cursor_y,
    })
}

fn compute_layout_cached<'a, V: TextView + ?Sized>(
    view: &V,
    inner: Rect,
    line_numbers: bool,
    cache: &'a mut TextareaCache,
) -> Option<TextareaLayoutRef<'a>> {
    if inner.width == 0 || inner.height == 0 {
        return None;
    }

    let lines = view.lines();
    let total_lines = lines.len().max(1);
    let digits = total_lines.to_string().len() as u16;
    let gutter_width = if line_numbers {
        (digits + 1).min(inner.width)
    } else {
        0
    };
    let content_width = inner.width.saturating_sub(gutter_width).max(1);
    let rev = view.content_revision();

    let cache_valid = cache.content_revision == rev
        && cache.content_width == content_width
        && cache.line_numbers == line_numbers;
    if !cache_valid {
        cache.content_revision = rev;
        cache.content_width = content_width;
        cache.line_numbers = line_numbers;
        cache.digits = digits;
        cache.gutter_width = gutter_width;
        cache.visual_rows.clear();
        for (row_idx, line) in lines.iter().enumerate() {
            for (i, (start, end)) in wrap_line_bytes(line, content_width).into_iter().enumerate() {
                cache.visual_rows.push(VisualRow {
                    line_idx: row_idx,
                    start,
                    end,
                    is_first_segment: i == 0,
                });
            }
        }
        if cache.visual_rows.is_empty() {
            cache.visual_rows.push(VisualRow {
                line_idx: 0,
                start: 0,
                end: 0,
                is_first_segment: true,
            });
        }
    } else {
        cache.digits = digits;
        cache.gutter_width = gutter_width;
    }

    let (cursor_row, cursor_col_char) = view.cursor();
    let cursor_row = cursor_row.min(lines.len().saturating_sub(1));
    let cursor_line = lines.get(cursor_row).map(|s| s.as_str()).unwrap_or("");
    let cursor_col_byte = byte_index_at_char(cursor_line, cursor_col_char);

    let mut cursor_visual_row = 0usize;
    for (i, row) in cache.visual_rows.iter().enumerate() {
        if row.line_idx != cursor_row {
            continue;
        }
        if (cursor_col_byte >= row.start && cursor_col_byte < row.end)
            || (cursor_col_byte == cursor_line.len() && row.end == cursor_line.len())
        {
            cursor_visual_row = i;
            break;
        }
    }

    let start_row = cursor_visual_row.saturating_sub(inner.height as usize - 1);
    let cursor_y = cursor_visual_row.saturating_sub(start_row) as u16;
    if cursor_y >= inner.height {
        return None;
    }

    let vrow = cache.visual_rows.get(cursor_visual_row)?;
    let seg_start = vrow.start.min(cursor_line.len());
    let seg_end = vrow.end.min(cursor_line.len());
    let cursor_in_row = cursor_col_byte.clamp(seg_start, seg_end);
    let prefix = &cursor_line[seg_start..cursor_in_row];
    let mut cursor_xoff: u16 = 0;
    for ch in prefix.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0) as u16;
        cursor_xoff = cursor_xoff.saturating_add(w.max(1));
    }
    if cursor_xoff >= content_width {
        cursor_xoff = content_width.saturating_sub(1);
    }

    Some(TextareaLayoutRef {
        inner,
        gutter_width: cache.gutter_width,
        digits: cache.digits,
        visual_rows: &cache.visual_rows,
        start_row,
        cursor_xoff,
        cursor_y,
    })
}

fn wrap_line_bytes(line: &str, width: u16) -> Vec<(usize, usize)> {
    let width = width.max(1);
    if line.is_empty() {
        return vec![(0, 0)];
    }

    let mut out = Vec::new();
    let mut start = 0usize;
    let mut cur_w: u16 = 0;

    for (idx, ch) in line.char_indices() {
        if idx < start {
            continue;
        }
        let w = UnicodeWidthChar::width(ch).unwrap_or(0) as u16;
        let w = w.max(1);

        if cur_w == 0 && w > width {
            let end = idx + ch.len_utf8();
            out.push((idx, end));
            start = end;
            cur_w = 0;
            continue;
        }

        if cur_w + w > width {
            out.push((start, idx));
            start = idx;
            cur_w = 0;
        }
        cur_w = cur_w.saturating_add(w);
    }

    if start <= line.len() {
        out.push((start, line.len()));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Modifier;

    struct TestView {
        lines: Vec<String>,
        cursor: (usize, usize),
        search: Option<String>,
        find: Option<char>,
    }

    impl TextView for TestView {
        fn lines(&self) -> &[String] {
            &self.lines
        }

        fn cursor(&self) -> (usize, usize) {
            self.cursor
        }

        fn search_pattern(&self) -> Option<&str> {
            self.search.as_deref()
        }

        fn find_target(&self) -> Option<char> {
            self.find
        }
    }

    #[test]
    fn render_highlights_search_matches() {
        let view = TestView {
            lines: vec![String::from("abc abc")],
            cursor: (0, 0),
            search: Some(String::from("abc")),
            find: None,
        };

        let area = Rect {
            x: 0,
            y: 0,
            width: 20,
            height: 3,
        };
        let mut buf = Buffer::empty(area);
        let textarea = Textarea::new(&view)
            .line_numbers(false)
            .cursor_visible(false);
        Widget::render(textarea, area, &mut buf);

        for x in [0u16, 1, 2, 4, 5, 6] {
            let cell = buf.cell((x, 0)).unwrap();
            assert_eq!(cell.style().bg, Some(Color::DarkGray));
        }
        let cell = buf.cell((3, 0)).unwrap();
        assert_ne!(cell.style().bg, Some(Color::DarkGray));
    }

    #[test]
    fn render_highlights_find_matches_on_cursor_row() {
        let view = TestView {
            lines: vec![String::from("abca"), String::from("bbbb")],
            cursor: (0, 0),
            search: None,
            find: Some('b'),
        };

        let area = Rect {
            x: 0,
            y: 0,
            width: 20,
            height: 3,
        };
        let mut buf = Buffer::empty(area);
        let textarea = Textarea::new(&view)
            .line_numbers(false)
            .cursor_visible(false);
        Widget::render(textarea, area, &mut buf);

        let cell = buf.cell((1, 0)).unwrap();
        assert!(cell.style().add_modifier.contains(Modifier::UNDERLINED));

        let cell = buf.cell((0, 1)).unwrap();
        assert!(!cell.style().add_modifier.contains(Modifier::UNDERLINED));
    }
}
