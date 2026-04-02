use std::ops::Range;

use pulldown_cmark::{Event, Options as ParseOptions, Tag, TagEnd};

use crate::tui::ratatui_md::style::patch::{StylePatch, StyledSpan};
use crate::tui::ratatui_md::style::sheet::SourceStyleSheet;

use crate::tui::ratatui_md::highlight::code::CodeHighlighter;

mod apply;
mod code_block;

use crate::tui::ratatui_md::core::line_layout::{compute_line_layout, line_index_for_offset};
use apply::{
    apply_footnote_definition_label, apply_range, apply_whole_line, apply_whole_lines_for_range,
};
use code_block::apply_code_block_text;
use code_block::{apply_syntect_code_block_text, start_code_highlighter_for_code_block};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InlinePatchKind {
    Emphasis,
    Strong,
    Strikethrough,
    SubSup,
    DefinitionListTitle,
}

#[derive(Debug, Clone, Copy)]
struct InlinePatchFrame {
    kind: InlinePatchKind,
    patch: StylePatch,
}

#[derive(Debug, Clone)]
struct PendingLink {
    start: usize,
    dest: String,
}

#[derive(Debug, Clone)]
pub struct ParsedMarkdownHighlighter<S: SourceStyleSheet> {
    revision: u64,
    cached: Vec<Vec<StyledSpan>>,
    styles: S,
    parse_options: ParseOptions,
}

impl<S: SourceStyleSheet> ParsedMarkdownHighlighter<S> {
    pub fn styled(styles: S) -> Self {
        let parse_options = crate::tui::ratatui_md::options::default_parse_options();
        Self {
            revision: 0,
            cached: Vec::new(),
            styles,
            parse_options,
        }
    }

    pub fn with_parse_options(mut self, parse_options: ParseOptions) -> Self {
        self.parse_options = parse_options;
        self
    }

    pub fn update(&mut self, revision: u64, markdown: &str) {
        let events =
            crate::tui::ratatui_md::core::parse::parse_events(markdown, self.parse_options);
        self.update_from_events(revision, markdown, &events);
    }

    pub fn update_from_events<'a>(
        &mut self,
        revision: u64,
        markdown: &'a str,
        events: &[(Event<'a>, Range<usize>)],
    ) {
        self.rebuild_from_iter(revision, markdown, events.iter().cloned());
    }

    pub fn spans_for_line(&self, line_idx: usize) -> &[StyledSpan] {
        self.cached
            .get(line_idx)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    fn rebuild_from_iter<'a, I>(&mut self, revision: u64, markdown: &'a str, iter: I)
    where
        I: Iterator<Item = (Event<'a>, Range<usize>)>,
    {
        let line_count = markdown.lines().count();
        if self.revision == revision && self.cached.len() == line_count {
            return;
        }
        self.revision = revision;
        self.cached.clear();
        self.cached.resize_with(line_count, Vec::new);

        let (line_starts, line_lengths) = compute_line_layout(markdown);

        let source_code_fence = self.styles.source_code_fence();
        let source_code_block = self.styles.source_code_block();
        let source_inline_code = self.styles.source_inline_code();
        let source_link = self.styles.source_link();
        let source_tag = self.styles.source_tag();
        let source_emphasis = self.styles.source_emphasis();
        let source_strong = self.styles.source_strong();
        let source_strikethrough = self.styles.source_strikethrough();
        let source_sub_sup = self.styles.source_sub_sup();
        let source_footnote_reference = self.styles.source_footnote_reference();
        let source_footnote_label = self.styles.source_footnote_label();
        let source_definition_list_term = self.styles.source_definition_list_term();
        let source_html_inline = self.styles.source_html_inline();
        let source_html_block = self.styles.source_html_block();
        let source_math = self.styles.source_math();
        let source_blockquote = self.styles.source_blockquote();
        let source_metadata_block = self.styles.source_metadata_block();
        let source_list_marker = self.styles.source_list_marker();
        let source_task_list_marker_checked = self.styles.source_task_list_marker(true);
        let source_task_list_marker_unchecked = self.styles.source_task_list_marker(false);

        let mut in_code_block = false;
        let mut blockquote_depth = 0usize;
        let mut in_metadata_block = false;
        let mut code_highlighter = CodeHighlighter::default();
        let mut pending_link: Option<PendingLink> = None;
        let mut inline_patch_stack: Vec<InlinePatchFrame> = Vec::new();

        for (event, range) in iter {
            match event {
                Event::Start(tag) => match tag {
                    Tag::Heading {
                        level,
                        id: _,
                        classes: _,
                        attrs: _,
                    } => {
                        if blockquote_depth > 0 {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_blockquote,
                            );
                        }
                        if in_metadata_block {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_metadata_block,
                            );
                        }
                        let heading_patch = self.styles.source_heading(level as u8);

                        let start_line = line_index_for_offset(&line_starts, range.start);
                        let mut end_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));

                        if end_line == start_line {
                            let next_line = start_line.saturating_add(1);
                            if next_line < line_starts.len() {
                                let line_start = line_starts[next_line];
                                let line_end = line_start
                                    .saturating_add(*line_lengths.get(next_line).unwrap_or(&0))
                                    .min(markdown.len());
                                if is_setext_underline_line(markdown, line_start, line_end) {
                                    end_line = next_line;
                                }
                            }
                        }

                        for line_idx in start_line..=end_line {
                            if line_idx >= self.cached.len() {
                                break;
                            }
                            let line_start = line_starts[line_idx];
                            let line_end = line_start
                                .saturating_add(*line_lengths.get(line_idx).unwrap_or(&0))
                                .min(markdown.len());
                            if line_start >= line_end {
                                continue;
                            }
                            apply_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                line_start..line_end,
                                heading_patch,
                            );
                        }
                    }
                    Tag::CodeBlock(kind) => {
                        #[cfg(not(feature = "fenced-code-highlight"))]
                        let _ = kind;

                        if blockquote_depth > 0 {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_blockquote,
                            );
                        }
                        if in_metadata_block {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_metadata_block,
                            );
                        }
                        in_code_block = true;
                        let open_line = line_index_for_offset(&line_starts, range.start);
                        apply_whole_line(
                            &mut self.cached,
                            &line_lengths,
                            open_line,
                            source_code_fence,
                        );
                        start_code_highlighter_for_code_block(&mut code_highlighter, kind);
                    }
                    Tag::BlockQuote(_) => {
                        blockquote_depth = blockquote_depth.saturating_add(1);
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range,
                            source_blockquote,
                        );
                    }
                    Tag::MetadataBlock(_) => {
                        in_metadata_block = true;
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range,
                            source_metadata_block,
                        );
                    }
                    Tag::Link { dest_url, .. } => {
                        if blockquote_depth > 0 {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_blockquote,
                            );
                        }
                        if in_metadata_block {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_metadata_block,
                            );
                        }
                        pending_link = Some(PendingLink {
                            start: range.start,
                            dest: dest_url.to_string(),
                        });
                    }
                    Tag::Emphasis => {
                        inline_patch_stack.push(InlinePatchFrame {
                            kind: InlinePatchKind::Emphasis,
                            patch: source_emphasis,
                        });
                    }
                    Tag::Strong => {
                        inline_patch_stack.push(InlinePatchFrame {
                            kind: InlinePatchKind::Strong,
                            patch: source_strong,
                        });
                    }
                    Tag::Strikethrough => {
                        inline_patch_stack.push(InlinePatchFrame {
                            kind: InlinePatchKind::Strikethrough,
                            patch: source_strikethrough,
                        });
                    }
                    Tag::Subscript | Tag::Superscript => {
                        inline_patch_stack.push(InlinePatchFrame {
                            kind: InlinePatchKind::SubSup,
                            patch: source_sub_sup,
                        });
                    }
                    Tag::DefinitionListTitle => {
                        inline_patch_stack.push(InlinePatchFrame {
                            kind: InlinePatchKind::DefinitionListTitle,
                            patch: source_definition_list_term,
                        });
                    }
                    Tag::FootnoteDefinition(label) => {
                        if blockquote_depth > 0 {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_blockquote,
                            );
                        }
                        if in_metadata_block {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_metadata_block,
                            );
                        }
                        apply_footnote_definition_label(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            markdown,
                            range,
                            label.as_ref(),
                            source_footnote_label,
                        );
                    }
                    Tag::Item => {
                        if blockquote_depth > 0 {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_blockquote,
                            );
                        }
                        if in_metadata_block {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_metadata_block,
                            );
                        }

                        let line_idx = line_index_for_offset(&line_starts, range.start);
                        if let Some((&line_start, &line_len)) =
                            line_starts.get(line_idx).zip(line_lengths.get(line_idx))
                        {
                            let line_end = line_start.saturating_add(line_len).min(markdown.len());
                            let start = range.start.min(line_end);
                            if start < line_end {
                                let slice = &markdown[start..line_end];
                                let bytes = slice.as_bytes();
                                let mut i = 0usize;
                                while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                                    i += 1;
                                }
                                if i < bytes.len()
                                    && (bytes[i] == b'-' || bytes[i] == b'*' || bytes[i] == b'+')
                                {
                                    i += 1;
                                    if i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                                        i += 1;
                                    }
                                } else {
                                    let digit_start = i;
                                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                                        i += 1;
                                    }
                                    if i > digit_start
                                        && i < bytes.len()
                                        && (bytes[i] == b'.' || bytes[i] == b')')
                                    {
                                        i += 1;
                                        if i < bytes.len()
                                            && (bytes[i] == b' ' || bytes[i] == b'\t')
                                        {
                                            i += 1;
                                        }
                                    } else {
                                        i = 0;
                                    }
                                }
                                if i > 0 {
                                    apply_range(
                                        &mut self.cached,
                                        &line_starts,
                                        &line_lengths,
                                        start..(start + i).min(line_end),
                                        source_list_marker,
                                    );

                                    let mut j = i;
                                    while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t')
                                    {
                                        j += 1;
                                    }
                                    if j + 2 < bytes.len()
                                        && bytes[j] == b'['
                                        && bytes[j + 2] == b']'
                                        && (bytes[j + 1] == b' '
                                            || bytes[j + 1] == b'x'
                                            || bytes[j + 1] == b'X')
                                    {
                                        let checked = bytes[j + 1] == b'x' || bytes[j + 1] == b'X';
                                        let mut k = j + 3;
                                        if k < bytes.len()
                                            && (bytes[k] == b' ' || bytes[k] == b'\t')
                                        {
                                            k += 1;
                                        }
                                        apply_range(
                                            &mut self.cached,
                                            &line_starts,
                                            &line_lengths,
                                            (start + j)..(start + k).min(line_end),
                                            if checked {
                                                source_task_list_marker_checked
                                            } else {
                                                source_task_list_marker_unchecked
                                            },
                                        );
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                },
                Event::End(tag_end) => match tag_end {
                    TagEnd::CodeBlock => {
                        if blockquote_depth > 0 {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_blockquote,
                            );
                        }
                        if in_metadata_block {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_metadata_block,
                            );
                        }
                        in_code_block = false;
                        let close_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        apply_whole_line(
                            &mut self.cached,
                            &line_lengths,
                            close_line,
                            source_code_fence,
                        );
                        code_highlighter.clear();
                    }
                    TagEnd::BlockQuote(_) => {
                        if blockquote_depth > 0 {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_blockquote,
                            );
                            blockquote_depth = blockquote_depth.saturating_sub(1);
                        }
                    }
                    TagEnd::MetadataBlock(_) => {
                        if in_metadata_block {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_metadata_block,
                            );
                            in_metadata_block = false;
                        }
                    }
                    TagEnd::Link => {
                        if blockquote_depth > 0 {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_blockquote,
                            );
                        }
                        if in_metadata_block {
                            apply_whole_lines_for_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                source_metadata_block,
                            );
                        }
                        if let Some(pending) = pending_link.take() {
                            let start = pending.start.min(markdown.len());
                            let end = range.end.min(markdown.len());
                            if start < end {
                                let slice = &markdown[start..end];
                                let url_range = slice
                                    .rfind(pending.dest.as_str())
                                    .map(|rel_start| {
                                        let s = start + rel_start;
                                        let e = s + pending.dest.len();
                                        (s, e)
                                    })
                                    .filter(|(s, e)| *s < *e && *e <= end);
                                if let Some((s, e)) = url_range {
                                    apply_range(
                                        &mut self.cached,
                                        &line_starts,
                                        &line_lengths,
                                        s..e,
                                        source_link,
                                    );
                                } else {
                                    apply_range(
                                        &mut self.cached,
                                        &line_starts,
                                        &line_lengths,
                                        start..end,
                                        source_link,
                                    );
                                }
                            }
                        }
                    }
                    TagEnd::Emphasis => {
                        pop_inline_patch(&mut inline_patch_stack, InlinePatchKind::Emphasis)
                    }
                    TagEnd::Strong => {
                        pop_inline_patch(&mut inline_patch_stack, InlinePatchKind::Strong)
                    }
                    TagEnd::Strikethrough => {
                        pop_inline_patch(&mut inline_patch_stack, InlinePatchKind::Strikethrough)
                    }
                    TagEnd::Subscript | TagEnd::Superscript => {
                        pop_inline_patch(&mut inline_patch_stack, InlinePatchKind::SubSup)
                    }
                    TagEnd::DefinitionListTitle => pop_inline_patch(
                        &mut inline_patch_stack,
                        InlinePatchKind::DefinitionListTitle,
                    ),
                    _ => {}
                },
                Event::Code(code) => {
                    if blockquote_depth > 0 {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_blockquote,
                        );
                    }
                    if in_metadata_block {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_metadata_block,
                        );
                    }
                    let start = range.start.min(markdown.len());
                    let end = range.end.min(markdown.len());
                    let mut target_range = start..end;
                    if start < end
                        && let Some(slice) = markdown.get(start..end)
                    {
                        let needle = code.as_ref();
                        let found = slice.rfind(needle).map(|rel_start| {
                            let s = start + rel_start;
                            let e = s + needle.len();
                            (s, e)
                        });
                        if let Some((s, e)) = found.filter(|(s, e)| *s < *e && *e <= end) {
                            target_range = s..e;
                        }
                    }
                    if target_range.start < target_range.end {
                        apply_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            target_range,
                            source_inline_code,
                        );
                    }
                }
                Event::FootnoteReference(_) => {
                    if blockquote_depth > 0 {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_blockquote,
                        );
                    }
                    if in_metadata_block {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_metadata_block,
                        );
                    }
                    apply_range(
                        &mut self.cached,
                        &line_starts,
                        &line_lengths,
                        range,
                        source_footnote_reference,
                    );
                }
                Event::InlineMath(_) | Event::DisplayMath(_) => {
                    if blockquote_depth > 0 {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_blockquote,
                        );
                    }
                    if in_metadata_block {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_metadata_block,
                        );
                    }
                    apply_range(
                        &mut self.cached,
                        &line_starts,
                        &line_lengths,
                        range,
                        source_math,
                    );
                }
                Event::Html(_) => {
                    if blockquote_depth > 0 {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_blockquote,
                        );
                    }
                    if in_metadata_block {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_metadata_block,
                        );
                    }
                    apply_range(
                        &mut self.cached,
                        &line_starts,
                        &line_lengths,
                        range,
                        source_html_block,
                    );
                }
                Event::InlineHtml(_) => {
                    if blockquote_depth > 0 {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_blockquote,
                        );
                    }
                    if in_metadata_block {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_metadata_block,
                        );
                    }
                    apply_range(
                        &mut self.cached,
                        &line_starts,
                        &line_lengths,
                        range,
                        source_html_inline,
                    );
                }
                Event::Text(_) if !in_code_block => {
                    if blockquote_depth > 0 {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_blockquote,
                        );
                    }
                    if in_metadata_block {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_metadata_block,
                        );
                    }
                    if !inline_patch_stack.is_empty() {
                        for f in &inline_patch_stack {
                            apply_range(
                                &mut self.cached,
                                &line_starts,
                                &line_lengths,
                                range.clone(),
                                f.patch,
                            );
                        }
                    }

                    for tag_range in find_tag_ranges(markdown, range.clone()) {
                        apply_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            tag_range,
                            source_tag,
                        );
                    }
                }
                Event::Text(_) if in_code_block => {
                    if blockquote_depth > 0 {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_blockquote,
                        );
                    }
                    if in_metadata_block {
                        apply_whole_lines_for_range(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            range.clone(),
                            source_metadata_block,
                        );
                    }
                    if code_highlighter.is_active() {
                        apply_syntect_code_block_text(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            markdown,
                            range.clone(),
                            &mut code_highlighter,
                        );
                    } else {
                        apply_code_block_text(
                            &mut self.cached,
                            &line_starts,
                            &line_lengths,
                            markdown,
                            range,
                            source_code_block,
                        );
                    }
                }
                _ => {}
            }
        }

        for spans in &mut self.cached {
            spans.sort_by_key(|s| (s.start_byte, s.end_byte));
            spans.dedup_by_key(|s| (s.start_byte, s.end_byte, s.patch));
        }
    }
}

fn pop_inline_patch(stack: &mut Vec<InlinePatchFrame>, kind: InlinePatchKind) {
    if let Some(pos) = stack.iter().rposition(|f| f.kind == kind) {
        stack.remove(pos);
    }
}

fn find_tag_ranges(source: &str, range: Range<usize>) -> Vec<Range<usize>> {
    let mut out = Vec::new();

    let start = range.start.min(source.len());
    let end = range.end.min(source.len());
    if start >= end {
        return out;
    }

    let mut scan = start;
    while scan < end {
        let Some(rel_hash) = source[scan..end].find('#') else {
            break;
        };
        let hash = scan + rel_hash;
        if !crate::tui::ratatui_md::core::tag::is_valid_tag_boundary(source, hash) {
            scan = hash + 1;
            continue;
        }

        let Some(tag_end) = parse_tag_end(source, hash, end) else {
            scan = hash + 1;
            continue;
        };

        out.push(hash..tag_end);
        scan = tag_end;
    }

    out
}

fn parse_tag_end(source: &str, hash_byte_index: usize, hard_end: usize) -> Option<usize> {
    let mut i = hash_byte_index;
    if source.as_bytes().get(i) != Some(&b'#') {
        return None;
    }
    i += 1;
    if i >= hard_end {
        return None;
    }

    let mut current_len = 0usize;

    while i < hard_end {
        let c = source[i..hard_end].chars().next()?;
        match c {
            '/' => {
                if current_len == 0 {
                    return None;
                }
                current_len = 0;
                i += c.len_utf8();
            }
            c if crate::tui::ratatui_md::core::tag::is_tag_char(c) => {
                current_len += 1;
                i += c.len_utf8();
            }
            _ => break,
        }
    }

    if current_len == 0 {
        return None;
    }
    Some(i)
}

fn is_setext_underline_line(source: &str, line_start: usize, line_end: usize) -> bool {
    if line_start >= line_end || line_start >= source.len() {
        return false;
    }
    let line_end = line_end.min(source.len());
    let Some(mut s) = source.get(line_start..line_end) else {
        return false;
    };
    s = s.trim();
    if s.is_empty() {
        return false;
    }
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first != '=' && first != '-' {
        return false;
    }
    chars.all(|c| c == first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::ratatui_md::style::sheet::{RenderStyleSheet, SourceStyleSheet};
    use ratatui::style::{Color, Style};

    #[test]
    fn update_from_events_matches_update() {
        let styles = crate::tui::ratatui_md::style::sheet::DefaultStyleSheet;
        let parse_options = crate::tui::ratatui_md::options::default_parse_options();
        let md = "# H1\n\nsee [a](url) and `code`\n";

        let mut a = ParsedMarkdownHighlighter::styled(styles).with_parse_options(parse_options);
        a.update(1, md);

        let parsed = crate::tui::ratatui_md::core::parsed::ParsedMarkdown::new(md, parse_options);
        let mut b = ParsedMarkdownHighlighter::styled(styles).with_parse_options(parse_options);
        b.update_from_events(1, md, parsed.events());

        for i in 0..md.lines().count() {
            assert_eq!(a.spans_for_line(i), b.spans_for_line(i));
        }
    }

    #[test]
    fn highlights_code_fences_and_code_lines() {
        #[derive(Clone, Copy)]
        struct TestStyleSheet;

        impl RenderStyleSheet for TestStyleSheet {
            fn heading(&self, _level: u8) -> Style {
                Style::new()
            }

            fn code(&self) -> Style {
                Style::new()
            }

            fn link(&self) -> Style {
                Style::new()
            }

            fn blockquote(&self) -> Style {
                Style::new()
            }

            fn metadata_block(&self) -> Style {
                Style::new()
            }
        }

        impl SourceStyleSheet for TestStyleSheet {}

        let styles = TestStyleSheet;
        let parse_options = crate::tui::ratatui_md::options::default_parse_options();
        let md = "```txt\nx\n```\n";

        let parsed = crate::tui::ratatui_md::core::parsed::ParsedMarkdown::new(md, parse_options);
        let mut h = ParsedMarkdownHighlighter::styled(styles).with_parse_options(parse_options);
        h.update_from_events(1, md, parsed.events());

        let fence = styles.source_code_fence();

        assert_eq!(
            h.spans_for_line(0),
            &[StyledSpan {
                start_byte: 0,
                end_byte: "```txt".len(),
                patch: fence
            }]
        );

        if crate::tui::ratatui_md::highlight::code::CodeHighlighter::supports_highlight() {
            let spans = h.spans_for_line(1);
            assert!(!spans.is_empty());
            assert_eq!(spans.first().unwrap().start_byte, 0);
            assert_eq!(spans.last().unwrap().end_byte, "x".len());
        } else {
            let code = styles.source_code_block();
            assert_eq!(
                h.spans_for_line(1),
                &[StyledSpan {
                    start_byte: 0,
                    end_byte: "x".len(),
                    patch: code
                }]
            );
        }

        assert_eq!(
            h.spans_for_line(2),
            &[StyledSpan {
                start_byte: 0,
                end_byte: "```".len(),
                patch: fence
            }]
        );
    }

    #[test]
    fn highlights_inline_emphasis_and_strong_text_only() {
        let styles = crate::tui::ratatui_md::style::sheet::DefaultStyleSheet;
        let parse_options = crate::tui::ratatui_md::options::default_parse_options();
        let md = "*it* **B**\n";

        let parsed = crate::tui::ratatui_md::core::parsed::ParsedMarkdown::new(md, parse_options);
        let mut h = ParsedMarkdownHighlighter::styled(styles).with_parse_options(parse_options);
        h.update_from_events(1, md, parsed.events());

        let emph = styles.source_emphasis();
        let strong = styles.source_strong();

        assert!(
            h.spans_for_line(0)
                .iter()
                .any(|s| s.start_byte == 1 && s.end_byte == 3 && s.patch == emph)
        );
        assert!(
            h.spans_for_line(0)
                .iter()
                .any(|s| s.start_byte == 7 && s.end_byte == 8 && s.patch == strong)
        );
    }

    #[test]
    fn emphasis_does_not_apply_to_inline_code() {
        let styles = crate::tui::ratatui_md::style::sheet::DefaultStyleSheet;
        let parse_options = crate::tui::ratatui_md::options::default_parse_options();
        let md = "*`x`*\n";

        let parsed = crate::tui::ratatui_md::core::parsed::ParsedMarkdown::new(md, parse_options);
        let mut h = ParsedMarkdownHighlighter::styled(styles).with_parse_options(parse_options);
        h.update_from_events(1, md, parsed.events());

        let code = styles.source_inline_code();
        assert_eq!(
            h.spans_for_line(0),
            &[StyledSpan {
                start_byte: 2,
                end_byte: 3,
                patch: code
            }]
        );
    }

    #[test]
    fn highlights_definition_list_term() {
        let styles = crate::tui::ratatui_md::style::sheet::DefaultStyleSheet;
        let parse_options = crate::tui::ratatui_md::options::default_parse_options();
        let md = "Term\n: def\n";

        let parsed = crate::tui::ratatui_md::core::parsed::ParsedMarkdown::new(md, parse_options);
        let mut h = ParsedMarkdownHighlighter::styled(styles).with_parse_options(parse_options);
        h.update_from_events(1, md, parsed.events());

        let term = styles.source_definition_list_term();
        assert!(
            h.spans_for_line(0)
                .iter()
                .any(|s| s.start_byte == 0 && s.end_byte == 4 && s.patch == term)
        );
    }

    #[test]
    fn highlights_footnote_reference_and_definition_label() {
        let styles = crate::tui::ratatui_md::style::sheet::DefaultStyleSheet;
        let parse_options = crate::tui::ratatui_md::options::default_parse_options();
        let md = "x[^a]y\n\n[^a]: def\n";

        let parsed = crate::tui::ratatui_md::core::parsed::ParsedMarkdown::new(md, parse_options);
        let mut h = ParsedMarkdownHighlighter::styled(styles).with_parse_options(parse_options);
        h.update_from_events(1, md, parsed.events());

        let footnote_ref = styles.source_footnote_reference();
        assert!(
            h.spans_for_line(0)
                .iter()
                .any(|s| s.start_byte == 1 && s.end_byte == 5 && s.patch == footnote_ref)
        );

        let footnote_label = styles.source_footnote_label();
        assert!(
            h.spans_for_line(2)
                .iter()
                .any(|s| s.start_byte == 0 && s.end_byte == 6 && s.patch == footnote_label)
        );
    }

    #[test]
    fn highlights_link_destination_only() {
        #[derive(Clone, Copy)]
        struct TestStyleSheet;

        impl RenderStyleSheet for TestStyleSheet {
            fn heading(&self, _level: u8) -> Style {
                Style::new()
            }

            fn code(&self) -> Style {
                Style::new()
            }

            fn link(&self) -> Style {
                Style::new().fg(Color::Red)
            }

            fn blockquote(&self) -> Style {
                Style::new()
            }

            fn metadata_block(&self) -> Style {
                Style::new()
            }
        }

        impl SourceStyleSheet for TestStyleSheet {}

        let styles = TestStyleSheet;
        let parse_options = crate::tui::ratatui_md::options::default_parse_options();
        let md = "[a](url)\n";

        let parsed = crate::tui::ratatui_md::core::parsed::ParsedMarkdown::new(md, parse_options);
        let mut h = ParsedMarkdownHighlighter::styled(styles).with_parse_options(parse_options);
        h.update_from_events(1, md, parsed.events());

        let link = styles.source_link();
        assert!(
            h.spans_for_line(0)
                .iter()
                .any(|s| s.start_byte == 4 && s.end_byte == 7 && s.patch == link)
        );
        assert!(
            !h.spans_for_line(0)
                .iter()
                .any(|s| s.start_byte == 0 && s.end_byte >= 3 && s.patch == link)
        );
    }
}
