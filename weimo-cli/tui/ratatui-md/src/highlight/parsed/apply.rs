use crate::tui::ratatui_md::style::patch::{StylePatch, StyledSpan};

use crate::tui::ratatui_md::core::line_layout::line_index_for_offset;

pub(super) fn apply_footnote_definition_label(
    cached: &mut [Vec<StyledSpan>],
    line_starts: &[usize],
    line_lengths: &[usize],
    source: &str,
    range: std::ops::Range<usize>,
    label: &str,
    patch: StylePatch,
) {
    if cached.is_empty() || source.is_empty() || range.start >= source.len() {
        return;
    }
    let line_idx = line_index_for_offset(line_starts, range.start);
    let Some((&line_start, &line_len)) = line_starts.get(line_idx).zip(line_lengths.get(line_idx))
    else {
        return;
    };
    let line_end = line_start.saturating_add(line_len).min(source.len());
    let Some(line) = source.get(line_start..line_end) else {
        return;
    };

    let needle = format!("[^{label}]");
    let Some(rel_start) = line.find(&needle) else {
        return;
    };

    let start = line_start + rel_start;
    let mut end = start.saturating_add(needle.len()).min(line_end);

    let bytes = source.as_bytes();
    if bytes.get(end) == Some(&b':') {
        end = end.saturating_add(1).min(line_end);
    }
    while end < line_end {
        match bytes.get(end) {
            Some(b' ' | b'\t') => end += 1,
            _ => break,
        }
    }

    if start < end {
        apply_range(cached, line_starts, line_lengths, start..end, patch);
    }
}

pub(super) fn apply_whole_lines_for_range(
    cached: &mut [Vec<StyledSpan>],
    line_starts: &[usize],
    line_lengths: &[usize],
    range: std::ops::Range<usize>,
    patch: StylePatch,
) {
    if cached.is_empty() || range.start >= range.end {
        return;
    }
    let start_line = line_index_for_offset(line_starts, range.start);
    let end_line = line_index_for_offset(line_starts, range.end.saturating_sub(1));
    for line_idx in start_line..=end_line {
        apply_whole_line(cached, line_lengths, line_idx, patch);
    }
}

pub(super) fn apply_whole_line(
    cached: &mut [Vec<StyledSpan>],
    line_lengths: &[usize],
    line_idx: usize,
    patch: StylePatch,
) {
    if line_idx >= cached.len() {
        return;
    }
    let line_len = *line_lengths.get(line_idx).unwrap_or(&0);
    if line_len == 0 {
        return;
    }
    cached[line_idx].push(StyledSpan {
        start_byte: 0,
        end_byte: line_len,
        patch,
    });
}

pub(super) fn apply_range(
    cached: &mut [Vec<StyledSpan>],
    line_starts: &[usize],
    line_lengths: &[usize],
    range: std::ops::Range<usize>,
    patch: StylePatch,
) {
    if cached.is_empty() {
        return;
    }
    let start = range.start;
    let end = range.end.max(start);
    if start == end {
        return;
    }

    let start_line = line_index_for_offset(line_starts, start);
    let end_line = line_index_for_offset(line_starts, end.saturating_sub(1));

    for line_idx in start_line..=end_line {
        if line_idx >= cached.len() {
            break;
        }
        let line_start = line_starts[line_idx];
        let line_len = line_lengths[line_idx];
        let line_end = line_start.saturating_add(line_len);

        let seg_start = start.max(line_start);
        let seg_end = end.min(line_end);
        if seg_start >= seg_end {
            continue;
        }

        cached[line_idx].push(StyledSpan {
            start_byte: seg_start - line_start,
            end_byte: seg_end - line_start,
            patch,
        });
    }
}
