use crate::tui::ratatui_md::style::patch::{StylePatch, StyledSpan};

use super::apply::apply_whole_line;
use crate::tui::ratatui_md::core::line_layout::line_index_for_offset;

use crate::tui::ratatui_md::highlight::code::CodeHighlighter;
use pulldown_cmark::CodeBlockKind;

pub(super) fn apply_code_block_text(
    cached: &mut [Vec<StyledSpan>],
    line_starts: &[usize],
    line_lengths: &[usize],
    source: &str,
    range: std::ops::Range<usize>,
    patch: StylePatch,
) {
    if range.start >= range.end || range.start >= source.len() {
        return;
    }
    let end = range.end.min(source.len());
    let slice = &source[range.start..end];
    let bytes = slice.as_bytes();
    let mut last = 0usize;

    for (i, &b) in bytes.iter().enumerate() {
        if b != b'\n' {
            continue;
        }
        let global_start = range.start + last;
        let line_idx = line_index_for_offset(line_starts, global_start);
        apply_whole_line(cached, line_lengths, line_idx, patch);
        last = i + 1;
    }

    if last < bytes.len() {
        let global_start = range.start + last;
        let line_idx = line_index_for_offset(line_starts, global_start);
        apply_whole_line(cached, line_lengths, line_idx, patch);
    }
}

pub(super) fn start_code_highlighter_for_code_block(
    code_highlighter: &mut CodeHighlighter,
    kind: CodeBlockKind<'_>,
) {
    let CodeBlockKind::Fenced(info) = kind else {
        code_highlighter.clear();
        return;
    };
    let token = info.split_whitespace().next().unwrap_or("");
    if token.is_empty() {
        code_highlighter.clear();
        return;
    }
    code_highlighter.start(token);
}

pub(super) fn apply_syntect_code_block_text(
    cached: &mut [Vec<StyledSpan>],
    line_starts: &[usize],
    line_lengths: &[usize],
    source: &str,
    range: std::ops::Range<usize>,
    code_highlighter: &mut CodeHighlighter,
) {
    if range.start >= range.end || range.start >= source.len() {
        return;
    }
    let end = range.end.min(source.len());
    let slice = &source[range.start..end];
    let bytes = slice.as_bytes();
    let mut last = 0usize;

    for (i, &b) in bytes.iter().enumerate() {
        if b != b'\n' {
            continue;
        }
        let global_start = range.start + last;
        let line_idx = line_index_for_offset(line_starts, global_start);
        apply_syntect_line(
            cached,
            line_starts,
            line_lengths,
            source,
            line_idx,
            code_highlighter,
        );
        last = i + 1;
    }

    if last < bytes.len() {
        let global_start = range.start + last;
        let line_idx = line_index_for_offset(line_starts, global_start);
        apply_syntect_line(
            cached,
            line_starts,
            line_lengths,
            source,
            line_idx,
            code_highlighter,
        );
    }
}

fn apply_syntect_line(
    cached: &mut [Vec<StyledSpan>],
    line_starts: &[usize],
    line_lengths: &[usize],
    source: &str,
    line_idx: usize,
    code_highlighter: &mut CodeHighlighter,
) {
    if line_idx >= cached.len() {
        return;
    }
    let line_len = *line_lengths.get(line_idx).unwrap_or(&0);
    if line_len == 0 {
        return;
    }
    let line_start = line_starts[line_idx];
    let line_end = line_start + line_len;
    let Some(line) = source.get(line_start..line_end) else {
        return;
    };
    let spans = code_highlighter.highlight_line(line);
    if spans.is_empty() {
        return;
    }
    cached[line_idx].extend(spans);
}
