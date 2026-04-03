use pulldown_cmark::{Alignment, Event, Options as ParseOptions, Parser, Tag, TagEnd};
use unicode_width::UnicodeWidthStr;

use crate::tui::ratatui_md::core::line_layout::{compute_line_layout, line_index_for_offset};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TablePrefix {
    indent: usize,
    quote_level: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TopLevelBlockKind {
    Paragraph,
    Heading,
    List,
    BlockQuote,
    CodeBlock,
    Table,
}

#[derive(Debug, Clone)]
struct TableReplacement {
    end_line_exclusive: usize,
    prefix: TablePrefix,
    alignments: Vec<Alignment>,
}

pub(crate) fn format_markdown(input: &str) -> String {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.is_empty() {
        return String::new();
    }

    let ends_with_newline = normalized.ends_with('\n');
    let lines: Vec<&str> = normalized.split('\n').collect();
    let displayed_line_count = normalized.lines().count();

    let (protected_lines, table_replacements, blank_before_line) = build_plan(
        &normalized,
        &lines,
        displayed_line_count,
        crate::tui::ratatui_md::options::default_parse_options(),
    );

    let mut out = String::with_capacity(normalized.len() + normalized.len() / 8);
    let mut last_emitted_collapsible_blank = false;
    let mut last_emitted_heading_level_ge_2 = false;
    let mut last_emitted_list_item_marker = false;
    let mut i = 0usize;

    while i < lines.len() {
        if ends_with_newline && i == lines.len() - 1 {
            break;
        }

        let line = lines[i];
        let line_trimmed_end = trim_line_end(line);

        let heading_formatted = format_atx_heading_spacing_level_ge_2(line_trimmed_end);
        let blockquote_formatted = format_blockquote_spacing(line_trimmed_end);
        let list_formatted = format_list_item_spacing(line_trimmed_end);
        let current_is_list_item =
            list_formatted.is_some() || looks_like_list_item_marker(line_trimmed_end);

        let mut needs_blank_before =
            i < displayed_line_count && blank_before_line.get(i).copied().unwrap_or(false);
        if needs_blank_before && last_emitted_list_item_marker && current_is_list_item {
            needs_blank_before = false;
        }
        if !needs_blank_before
            && last_emitted_heading_level_ge_2
            && !last_emitted_collapsible_blank
            && !line_trimmed_end.is_empty()
        {
            needs_blank_before = true;
        }
        if !needs_blank_before
            && i < displayed_line_count
            && matches!(
                line.as_bytes().first().copied(),
                Some(b) if b != b' ' && b != b'\t'
            )
            && heading_formatted.is_some()
        {
            needs_blank_before = true;
        }
        if !needs_blank_before
            && list_formatted.is_some()
            && !last_emitted_list_item_marker
            && !last_emitted_collapsible_blank
            && !out.is_empty()
        {
            needs_blank_before = true;
        }

        if needs_blank_before && !out.is_empty() && !last_emitted_collapsible_blank {
            push_line(&mut out, "");
            last_emitted_collapsible_blank = true;
            last_emitted_heading_level_ge_2 = false;
            last_emitted_list_item_marker = false;
        }

        if i < displayed_line_count && protected_lines.get(i).copied().unwrap_or(false) {
            push_line(&mut out, lines[i]);
            if !lines[i].is_empty() {
                last_emitted_collapsible_blank = false;
                last_emitted_heading_level_ge_2 = false;
                last_emitted_list_item_marker = false;
            }
            i += 1;
            continue;
        }

        if i < displayed_line_count
            && let Some(repl) = table_replacements.get(i).and_then(|x| x.as_ref())
        {
            let rendered = format_table_block(
                &lines[i..repl.end_line_exclusive.min(lines.len())],
                repl.prefix,
                &repl.alignments,
            );
            out.push_str(&rendered);
            last_emitted_collapsible_blank = false;
            last_emitted_heading_level_ge_2 = false;
            last_emitted_list_item_marker = false;
            i = repl.end_line_exclusive;
            continue;
        }

        if let Some(formatted) = heading_formatted {
            if formatted.is_empty() {
                if !last_emitted_collapsible_blank {
                    push_line(&mut out, &formatted);
                    last_emitted_collapsible_blank = true;
                    last_emitted_heading_level_ge_2 = false;
                    last_emitted_list_item_marker = false;
                }
            } else {
                push_line(&mut out, &formatted);
                last_emitted_collapsible_blank = false;
                last_emitted_heading_level_ge_2 = looks_like_atx_heading_level_ge_2(&formatted);
                last_emitted_list_item_marker = looks_like_list_item_marker(&formatted);
            }
            i += 1;
            continue;
        }

        if let Some(formatted) = blockquote_formatted {
            if formatted.is_empty() {
                if !last_emitted_collapsible_blank {
                    push_line(&mut out, &formatted);
                    last_emitted_collapsible_blank = true;
                    last_emitted_heading_level_ge_2 = false;
                    last_emitted_list_item_marker = false;
                }
            } else {
                push_line(&mut out, &formatted);
                last_emitted_collapsible_blank = false;
                last_emitted_heading_level_ge_2 = looks_like_atx_heading_level_ge_2(&formatted);
                last_emitted_list_item_marker = looks_like_list_item_marker(&formatted);
            }
            i += 1;
            continue;
        }

        if let Some(formatted) = list_formatted {
            if formatted.is_empty() {
                if !last_emitted_collapsible_blank {
                    push_line(&mut out, &formatted);
                    last_emitted_collapsible_blank = true;
                    last_emitted_heading_level_ge_2 = false;
                    last_emitted_list_item_marker = false;
                }
            } else {
                push_line(&mut out, &formatted);
                last_emitted_collapsible_blank = false;
                last_emitted_heading_level_ge_2 = looks_like_atx_heading_level_ge_2(&formatted);
                last_emitted_list_item_marker = looks_like_list_item_marker(&formatted);
            }
            i += 1;
            continue;
        }

        if line_trimmed_end.is_empty() {
            if !last_emitted_collapsible_blank {
                push_line(&mut out, line_trimmed_end);
                last_emitted_collapsible_blank = true;
                last_emitted_heading_level_ge_2 = false;
                last_emitted_list_item_marker = false;
            }
        } else {
            push_line(&mut out, line_trimmed_end);
            last_emitted_collapsible_blank = false;
            last_emitted_heading_level_ge_2 = looks_like_atx_heading_level_ge_2(line_trimmed_end);
            last_emitted_list_item_marker = looks_like_list_item_marker(line_trimmed_end);
        }
        i += 1;
    }

    if !ends_with_newline && out.ends_with('\n') {
        out.pop();
    }

    out
}

fn looks_like_atx_heading_level_ge_2(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    if i > 3 || i == bytes.len() {
        return false;
    }

    let mut j = i;
    while j < bytes.len() && bytes[j] == b'#' {
        j += 1;
    }
    let hashes = j - i;
    if !(2..=6).contains(&hashes) || j >= bytes.len() {
        return false;
    }

    if bytes[j] != b' ' && bytes[j] != b'\t' {
        return false;
    }

    let content = line[j..].trim_start_matches([' ', '\t']);
    !content.is_empty()
}

fn looks_like_list_item_marker(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    if i > 3 || i >= bytes.len() {
        return false;
    }

    let trimmed = line.trim();
    if looks_like_thematic_break(trimmed) {
        return false;
    }

    let marker = bytes[i];
    if marker == b'-' || marker == b'+' || marker == b'*' {
        i + 1 < bytes.len() && is_space_or_tab(bytes[i + 1])
    } else if marker.is_ascii_digit() {
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == i || j >= bytes.len() {
            return false;
        }
        let sep = bytes[j];
        if sep != b'.' && sep != b')' {
            return false;
        }
        j + 1 < bytes.len() && is_space_or_tab(bytes[j + 1])
    } else {
        false
    }
}

fn build_plan(
    source: &str,
    lines: &[&str],
    displayed_line_count: usize,
    parse_options: ParseOptions,
) -> (Vec<bool>, Vec<Option<TableReplacement>>, Vec<bool>) {
    let (line_starts, _) = compute_line_layout(source);
    let mut protected_lines = vec![false; displayed_line_count];
    let mut table_replacements: Vec<Option<TableReplacement>> = vec![None; displayed_line_count];
    let mut blank_before_line = vec![false; displayed_line_count];

    let mut open_code_block: Option<usize> = None;
    let mut pending_table: Option<(usize, TablePrefix, Vec<Alignment>)> = None;

    let mut list_depth = 0usize;
    let mut blockquote_depth = 0usize;
    let mut open_top_level_blocks: Vec<(TopLevelBlockKind, usize)> = Vec::new();
    let mut top_level_blocks: Vec<(usize, usize)> = Vec::new();

    for (event, range) in Parser::new_ext(source, parse_options).into_offset_iter() {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {
                    if list_depth == 0 && blockquote_depth == 0 {
                        let start_line = line_index_for_offset(&line_starts, range.start);
                        open_top_level_blocks.push((TopLevelBlockKind::Paragraph, start_line));
                    }
                }
                Tag::Heading { .. } => {
                    if list_depth == 0 && blockquote_depth == 0 {
                        let start_line = line_index_for_offset(&line_starts, range.start);
                        open_top_level_blocks.push((TopLevelBlockKind::Heading, start_line));
                    }
                }
                Tag::BlockQuote(_) => {
                    if list_depth == 0 && blockquote_depth == 0 {
                        let start_line = line_index_for_offset(&line_starts, range.start);
                        open_top_level_blocks.push((TopLevelBlockKind::BlockQuote, start_line));
                    }
                    blockquote_depth += 1;
                }
                Tag::List(_) => {
                    if list_depth == 0 && blockquote_depth == 0 {
                        let start_line = line_index_for_offset(&line_starts, range.start);
                        open_top_level_blocks.push((TopLevelBlockKind::List, start_line));
                    }
                    list_depth += 1;
                }
                Tag::CodeBlock(_) => {
                    let start_line = line_index_for_offset(&line_starts, range.start);
                    open_code_block = Some(start_line);
                    if list_depth == 0 && blockquote_depth == 0 {
                        open_top_level_blocks.push((TopLevelBlockKind::CodeBlock, start_line));
                    }
                }
                Tag::Table(alignments) => {
                    let start_line = line_index_for_offset(&line_starts, range.start);
                    if start_line < displayed_line_count {
                        let prefix = lines
                            .get(start_line)
                            .map(|l| parse_table_prefix(trim_line_end(l)).0)
                            .unwrap_or(TablePrefix {
                                indent: 0,
                                quote_level: 0,
                            });
                        pending_table = Some((start_line, prefix, alignments));
                    }
                    if list_depth == 0 && blockquote_depth == 0 {
                        open_top_level_blocks.push((TopLevelBlockKind::Table, start_line));
                    }
                }
                _ => {}
            },
            Event::End(tag_end) => match tag_end {
                TagEnd::Paragraph => {
                    if list_depth == 0
                        && blockquote_depth == 0
                        && let Some((TopLevelBlockKind::Paragraph, start_line)) =
                            open_top_level_blocks.pop()
                    {
                        let end_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        top_level_blocks.push((start_line, end_line));
                    }
                }
                TagEnd::Heading(_) => {
                    if list_depth == 0
                        && blockquote_depth == 0
                        && let Some((TopLevelBlockKind::Heading, start_line)) =
                            open_top_level_blocks.pop()
                    {
                        let end_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        top_level_blocks.push((start_line, end_line));
                    }
                }
                TagEnd::BlockQuote(_) => {
                    let is_top_level_close = list_depth == 0 && blockquote_depth == 1;
                    blockquote_depth = blockquote_depth.saturating_sub(1);
                    if is_top_level_close
                        && let Some((TopLevelBlockKind::BlockQuote, start_line)) =
                            open_top_level_blocks.pop()
                    {
                        let end_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        top_level_blocks.push((start_line, end_line));
                    }
                }
                TagEnd::List(_) => {
                    let is_top_level_close = list_depth == 1 && blockquote_depth == 0;
                    list_depth = list_depth.saturating_sub(1);
                    if is_top_level_close
                        && let Some((TopLevelBlockKind::List, start_line)) =
                            open_top_level_blocks.pop()
                    {
                        let end_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        top_level_blocks.push((start_line, end_line));
                    }
                }
                TagEnd::CodeBlock => {
                    if let Some(open_line) = open_code_block.take() {
                        let close_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        let start = open_line.min(close_line);
                        let end_exclusive = open_line
                            .max(close_line)
                            .saturating_add(1)
                            .min(displayed_line_count);
                        for idx in start..end_exclusive {
                            if let Some(slot) = protected_lines.get_mut(idx) {
                                *slot = true;
                            }
                        }
                    }

                    if list_depth == 0
                        && blockquote_depth == 0
                        && let Some((TopLevelBlockKind::CodeBlock, start_line)) =
                            open_top_level_blocks.pop()
                    {
                        let end_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        top_level_blocks.push((start_line, end_line));
                    }
                }
                TagEnd::Table => {
                    if let Some((start_line, prefix, alignments)) = pending_table.take() {
                        let close_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        let end_line_exclusive =
                            close_line.saturating_add(1).min(displayed_line_count);
                        if start_line < displayed_line_count {
                            table_replacements[start_line] = Some(TableReplacement {
                                end_line_exclusive,
                                prefix,
                                alignments,
                            });
                        }
                    }

                    if list_depth == 0
                        && blockquote_depth == 0
                        && let Some((TopLevelBlockKind::Table, start_line)) =
                            open_top_level_blocks.pop()
                    {
                        let end_line =
                            line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                        top_level_blocks.push((start_line, end_line));
                    }
                }
                _ => {}
            },
            Event::Rule => {
                if list_depth == 0 && blockquote_depth == 0 {
                    let start_line = line_index_for_offset(&line_starts, range.start);
                    let end_line = line_index_for_offset(&line_starts, range.end.saturating_sub(1));
                    top_level_blocks.push((start_line, end_line));
                }
            }
            _ => {}
        }
    }

    top_level_blocks.sort_by_key(|(start, end)| (*start, *end));
    for window in top_level_blocks.windows(2) {
        if let [prev, next] = window {
            let (_, prev_end) = *prev;
            let (next_start, _) = *next;
            if next_start == prev_end.saturating_add(1) && next_start < displayed_line_count {
                blank_before_line[next_start] = true;
            }
        }
    }

    (protected_lines, table_replacements, blank_before_line)
}

fn trim_line_end(s: &str) -> &str {
    s.trim_end_matches([' ', '\t'])
}

fn push_line(out: &mut String, line: &str) {
    out.push_str(line);
    out.push('\n');
}

fn is_space_or_tab(c: u8) -> bool {
    c == b' ' || c == b'\t'
}

fn parse_table_prefix(line: &str) -> (TablePrefix, &str) {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }

    let indent = i;
    let mut quote_level = 0usize;
    let mut j = i;
    loop {
        while j < bytes.len() && is_space_or_tab(bytes[j]) {
            j += 1;
        }
        if j < bytes.len() && bytes[j] == b'>' {
            quote_level += 1;
            j += 1;
            continue;
        }
        break;
    }

    while j < bytes.len() && is_space_or_tab(bytes[j]) {
        j += 1;
    }

    (
        TablePrefix {
            indent,
            quote_level,
        },
        &line[j..],
    )
}

fn render_table_prefix(prefix: TablePrefix) -> String {
    let mut out = String::new();
    out.push_str(&" ".repeat(prefix.indent));
    if prefix.quote_level > 0 {
        out.push_str(&">".repeat(prefix.quote_level));
        out.push(' ');
    }
    out
}

fn format_table_block(lines: &[&str], prefix: TablePrefix, alignments: &[Alignment]) -> String {
    if lines.len() < 2 {
        let mut out = String::new();
        for &line in lines {
            out.push_str(trim_line_end(line));
            out.push('\n');
        }
        return out;
    }

    let header_line = trim_line_end(lines[0]);
    let (_, header) = parse_table_prefix(header_line);
    let header_cells = parse_table_row_cells(header);

    let mut rows: Vec<Vec<String>> = Vec::new();
    for &line in lines.iter().skip(2) {
        let line = trim_line_end(line);
        let (_, body) = parse_table_prefix(line);
        if body.trim().is_empty() {
            continue;
        }
        rows.push(parse_table_row_cells(body));
    }

    render_table(prefix, alignments, &header_cells, &rows)
}

fn parse_table_row_cells(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let mut s = trimmed;
    if let Some(rest) = s.strip_prefix('|') {
        s = rest;
    }
    if let Some(rest) = s.strip_suffix('|') {
        s = rest;
    }

    split_pipes_respecting_code(s)
        .into_iter()
        .map(|c| c.trim().to_string())
        .collect()
}

fn split_pipes_respecting_code(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut buf = String::new();

    let mut in_code: Option<usize> = None;
    let mut escape = false;

    let mut iter = s.chars().peekable();
    while let Some(c) = iter.next() {
        if escape {
            buf.push(c);
            escape = false;
            continue;
        }
        if c == '\\' {
            buf.push(c);
            escape = true;
            continue;
        }

        if c == '`' {
            let mut run = 1usize;
            while let Some('`') = iter.peek().copied() {
                iter.next();
                run += 1;
            }
            for _ in 0..run {
                buf.push('`');
            }
            match in_code {
                None => in_code = Some(run),
                Some(open) if open == run => in_code = None,
                Some(_) => {}
            }
            continue;
        }

        if c == '|' && in_code.is_none() {
            out.push(std::mem::take(&mut buf));
            continue;
        }

        buf.push(c);
    }

    out.push(buf);
    out
}

fn render_table(
    prefix: TablePrefix,
    alignments: &[Alignment],
    header: &[String],
    rows: &[Vec<String>],
) -> String {
    let columns = alignments
        .len()
        .max(header.len())
        .max(rows.iter().map(|r| r.len()).max().unwrap_or(0));

    let mut aligns: Vec<Alignment> = alignments.to_vec();
    while aligns.len() < columns {
        aligns.push(Alignment::None);
    }

    let mut normalized_header = header.to_vec();
    while normalized_header.len() < columns {
        normalized_header.push(String::new());
    }

    let mut normalized_rows = rows.to_vec();
    for row in &mut normalized_rows {
        while row.len() < columns {
            row.push(String::new());
        }
    }

    let mut col_widths = vec![0usize; columns];
    for (col, cell) in normalized_header.iter().enumerate() {
        col_widths[col] = col_widths[col].max(cell_width(cell));
    }
    for row in &normalized_rows {
        for (col, cell) in row.iter().enumerate() {
            col_widths[col] = col_widths[col].max(cell_width(cell));
        }
    }

    let prefix_str = render_table_prefix(prefix);
    let mut out = String::new();

    out.push_str(&prefix_str);
    out.push_str(&format_table_row(&normalized_header, &col_widths, &aligns));
    out.push('\n');

    out.push_str(&prefix_str);
    out.push_str(&format_separator_row(&col_widths, &aligns));
    out.push('\n');

    for row in &normalized_rows {
        out.push_str(&prefix_str);
        out.push_str(&format_table_row(row, &col_widths, &aligns));
        out.push('\n');
    }

    out
}

fn format_atx_heading_spacing_level_ge_2(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    if i > 3 || i == bytes.len() {
        return None;
    }

    let mut j = i;
    while j < bytes.len() && bytes[j] == b'#' {
        j += 1;
    }
    let hashes = j - i;
    if !(2..=6).contains(&hashes) {
        return None;
    }

    let after = &line[j..];
    let content = after.trim_start_matches([' ', '\t']);
    if content.is_empty() {
        return None;
    }

    let formatted = format!("{}{} {}", &line[..i], "#".repeat(hashes), content);
    if formatted == line {
        None
    } else {
        Some(formatted)
    }
}

fn format_blockquote_spacing(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    if i > 3 || i >= bytes.len() || bytes[i] != b'>' {
        return None;
    }

    let mut level = 0usize;
    let mut j = i;
    while j < bytes.len() {
        if bytes[j] == b'>' {
            level += 1;
            j += 1;
            while j < bytes.len() && is_space_or_tab(bytes[j]) {
                j += 1;
            }
            continue;
        }
        if is_space_or_tab(bytes[j]) {
            j += 1;
            continue;
        }
        break;
    }

    if level == 0 {
        return None;
    }

    let content = line[j..].trim_start_matches([' ', '\t']);
    let mut out = String::new();
    out.push_str(&line[..i]);
    out.push_str(&">".repeat(level));
    if !content.is_empty() {
        out.push(' ');
        out.push_str(content);
    }

    if out == line { None } else { Some(out) }
}

fn looks_like_thematic_break(trimmed: &str) -> bool {
    let mut chars = trimmed.chars();
    let c = match chars.next() {
        Some(c) => c,
        None => return false,
    };
    if c != '-' && c != '*' && c != '_' {
        return false;
    }
    if trimmed.chars().all(|x| x == c) {
        trimmed.chars().count() >= 3
    } else {
        false
    }
}

fn format_list_item_spacing(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    if i > 3 || i >= bytes.len() {
        return None;
    }

    let trimmed = line.trim();
    if looks_like_thematic_break(trimmed) {
        return None;
    }

    let marker = bytes[i];
    if marker == b'-' || marker == b'+' || marker == b'*' {
        let mut j = i + 1;
        while j < bytes.len() && is_space_or_tab(bytes[j]) {
            j += 1;
        }

        if j + 2 < bytes.len()
            && bytes[j] == b'['
            && bytes[j + 2] == b']'
            && (bytes[j + 1] == b' ' || bytes[j + 1] == b'x' || bytes[j + 1] == b'X')
        {
            let checkbox = &line[j..j + 3];
            let mut k = j + 3;
            while k < bytes.len() && is_space_or_tab(bytes[k]) {
                k += 1;
            }
            let content = &line[k..];
            let mut out = String::new();
            out.push_str(&line[..i]);
            out.push(marker as char);
            out.push(' ');
            out.push_str(checkbox);
            if !content.is_empty() {
                out.push(' ');
                out.push_str(content);
            }
            if out == line { None } else { Some(out) }
        } else {
            let content = &line[j..];
            let mut out = String::new();
            out.push_str(&line[..i]);
            out.push(marker as char);
            if !content.is_empty() {
                out.push(' ');
                out.push_str(content);
            }
            if out == line { None } else { Some(out) }
        }
    } else if marker.is_ascii_digit() {
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == i || j >= bytes.len() {
            return None;
        }
        let sep = bytes[j];
        if sep != b'.' && sep != b')' {
            return None;
        }
        let mut k = j + 1;
        while k < bytes.len() && is_space_or_tab(bytes[k]) {
            k += 1;
        }
        let content = &line[k..];
        let mut out = String::new();
        out.push_str(&line[..i]);
        out.push_str(&line[i..=j]);
        if !content.is_empty() {
            out.push(' ');
            out.push_str(content);
        }
        if out == line { None } else { Some(out) }
    } else {
        None
    }
}

fn cell_width(cell: &str) -> usize {
    UnicodeWidthStr::width(cell)
}

fn pad_cell(cell: &str, width: usize, align: Alignment) -> String {
    let w = cell_width(cell);
    if w >= width {
        return cell.to_string();
    }
    let pad = width - w;
    match align {
        Alignment::Right => format!("{}{}", " ".repeat(pad), cell),
        Alignment::Center => {
            let left = pad / 2;
            let right = pad - left;
            format!("{}{}{}", " ".repeat(left), cell, " ".repeat(right))
        }
        Alignment::Left | Alignment::None => format!("{}{}", cell, " ".repeat(pad)),
    }
}

fn format_table_row(cells: &[String], col_widths: &[usize], aligns: &[Alignment]) -> String {
    let mut out = String::new();
    out.push('|');
    for (i, cell) in cells.iter().enumerate() {
        let width = col_widths.get(i).copied().unwrap_or(0);
        let align = aligns.get(i).copied().unwrap_or(Alignment::None);
        out.push(' ');
        out.push_str(&pad_cell(cell, width, align));
        out.push(' ');
        out.push('|');
    }
    out
}

fn format_separator_row(col_widths: &[usize], aligns: &[Alignment]) -> String {
    let mut out = String::new();
    out.push('|');
    for (i, width) in col_widths.iter().enumerate() {
        let align = aligns.get(i).copied().unwrap_or(Alignment::None);
        let n = (*width).max(3);
        let cell = match align {
            Alignment::Left => format!(":{}", "-".repeat(n.saturating_sub(1))),
            Alignment::Right => format!("{}:", "-".repeat(n.saturating_sub(1))),
            Alignment::Center => format!(":{}:", "-".repeat(n.saturating_sub(2))),
            Alignment::None => "-".repeat(n),
        };
        out.push(' ');
        out.push_str(&cell);
        out.push(' ');
        out.push('|');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::format_markdown;

    #[test]
    fn atx_heading_spacing_level_1_is_preserved() {
        assert_eq!(format_markdown("#Title\n"), "#Title\n");
        assert_eq!(format_markdown("# Title\n"), "# Title\n");
    }

    #[test]
    fn atx_heading_spacing_level_ge_2_is_normalized() {
        assert_eq!(format_markdown("##Title\n"), "## Title\n");
        assert_eq!(format_markdown("   ###\tTitle\n"), "   ### Title\n");
    }

    #[test]
    fn blockquote_spacing_is_normalized() {
        assert_eq!(format_markdown(">foo\n"), "> foo\n");
        assert_eq!(format_markdown(" >\t>\tfoo\n"), " >> foo\n");
    }

    #[test]
    fn list_spacing_is_normalized() {
        assert_eq!(format_markdown("-foo\n"), "- foo\n");
        assert_eq!(format_markdown("  -\t[x]\tfoo\n"), "  - [x] foo\n");
        assert_eq!(format_markdown("1.\tfoo\n"), "1. foo\n");
        assert_eq!(format_markdown("---\n"), "---\n");
    }

    #[test]
    fn code_blocks_are_protected() {
        let input = "a  \n```rust\nlet x = 1;  \n```\n";
        let expected = "a\n\n```rust\nlet x = 1;  \n```\n";
        assert_eq!(format_markdown(input), expected);

        let input = "    let x = 1;  \n\ntext\t \n";
        let expected = "    let x = 1;  \n\ntext\n";
        assert_eq!(format_markdown(input), expected);
    }

    #[test]
    fn tables_are_formatted_from_parser_events() {
        let input = "|a|b|\n|--|--:|\n|`x|y`|z|\n";
        let expected = "| a     | b |\n| ----- | --: |\n| `x|y` | z |\n";
        assert_eq!(format_markdown(input), expected);

        let input = "> |a|b|\n> |-|--|\n> |c|d|\n";
        let expected = "> | a | b |\n> | --- | --- |\n> | c | d |\n";
        assert_eq!(format_markdown(input), expected);
    }

    #[test]
    fn non_tables_with_pipes_are_not_reformatted_as_tables() {
        assert_eq!(format_markdown("a|b \n"), "a|b\n");
    }

    #[test]
    fn collapses_multiple_blank_lines_outside_code_blocks() {
        assert_eq!(format_markdown("a\n\n\nb\n"), "a\n\nb\n");
        assert_eq!(format_markdown("a\n \n\t\nb\n"), "a\n\nb\n");
    }

    #[test]
    fn inserts_blank_line_between_adjacent_top_level_blocks() {
        assert_eq!(format_markdown("##Title\ntext\n"), "## Title\n\ntext\n");
        assert_eq!(format_markdown("text\n-foo\n"), "text\n\n- foo\n");
        assert_eq!(
            format_markdown("text\n```rust\nx\n```\n"),
            "text\n\n```rust\nx\n```\n"
        );
    }

    #[test]
    fn does_not_collapse_blank_lines_inside_code_blocks() {
        let input = "```txt\n\n\n```\n\n\nx\n";
        let expected = "```txt\n\n\n```\n\nx\n";
        assert_eq!(format_markdown(input), expected);
    }

    #[test]
    fn inserts_blank_line_before_table_block() {
        let input = "text\n|a|b|\n|-|-|\n|c|d|\n";
        let expected = "text\n\n| a | b |\n| --- | --- |\n| c | d |\n";
        assert_eq!(format_markdown(input), expected);
    }
}
