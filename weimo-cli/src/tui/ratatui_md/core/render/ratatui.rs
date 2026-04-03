use itertools::{Itertools, Position};
use pulldown_cmark::Alignment;
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use unicode_width::UnicodeWidthStr;

use crate::tui::ratatui_md::highlight::code::CodeHighlighter;

use super::inline_renderer::{
    InlineBreakMode, InlineRenderPolicy, InlineSink, InlineStyleMode, TableCellSink,
    render_inlines as render_inline_inlines,
};
use crate::tui::ratatui_md::core::ir::{
    Block, DefinitionListItem, Document, Inline, TableRow as IrTableRow,
};
use crate::tui::ratatui_md::options::RenderOptions;
use crate::tui::ratatui_md::options::{Options, TaskListMarkerStyle};
use crate::tui::ratatui_md::style::sheet::RenderStyleSheet;

#[derive(Default, Clone)]
struct TableCell<'a> {
    spans: Vec<Span<'a>>,
    width: usize,
}

pub(crate) fn render_document<'a, S: RenderStyleSheet>(
    doc: &Document,
    options: &Options<S>,
) -> Text<'a> {
    let mut renderer = RatatuiRenderer::new(options);
    renderer.render_blocks(&doc.blocks);
    renderer.text
}

struct RatatuiRenderer<'a, S: RenderStyleSheet> {
    text: Text<'a>,
    styles: S,
    render: RenderOptions,
    render_cfg: &'static crate::tui::ratatui_md::config::toml::ResolvedRenderConfig,
    inline_styles: Vec<Style>,
    line_prefixes: Vec<Span<'a>>,
    line_styles: Vec<Style>,
    list_indices: Vec<Option<u64>>,
    code_highlighter: CodeHighlighter,
    needs_newline: bool,
    in_metadata_block: bool,
}

struct RatatuiInlineSink<'a, 'r, S: RenderStyleSheet> {
    renderer: &'r mut RatatuiRenderer<'a, S>,
    in_table_cell: bool,
}

impl<'a, 'r, S: RenderStyleSheet> InlineSink<'a> for RatatuiInlineSink<'a, 'r, S> {
    fn push_span(&mut self, span: Span<'a>) {
        self.renderer.push_span(span);
    }

    fn hard_break(&mut self) {
        self.renderer.hard_break();
    }

    fn render_text_with_style(&mut self, text: &str, style: Style) {
        self.renderer
            .render_text_with_style(text, style, self.in_table_cell);
    }
}

impl<'a, S: RenderStyleSheet> RatatuiRenderer<'a, S> {
    fn new(options: &Options<S>) -> Self {
        Self {
            text: Text::default(),
            styles: options.styles.clone(),
            render: options.render,
            render_cfg: crate::tui::ratatui_md::config::toml::resolved_render_config(),
            inline_styles: Vec::new(),
            line_prefixes: Vec::new(),
            line_styles: Vec::new(),
            list_indices: Vec::new(),
            code_highlighter: CodeHighlighter::default(),
            needs_newline: false,
            in_metadata_block: false,
        }
    }

    fn render_blocks(&mut self, blocks: &[Block]) {
        for block in blocks {
            self.render_block(block);
        }
    }

    fn render_block(&mut self, block: &Block) {
        match block {
            Block::Paragraph(inlines) => self.render_paragraph(inlines),
            Block::Heading { level, inlines } => self.render_heading(*level, inlines),
            Block::Quote(blocks) => self.render_blockquote(blocks),
            Block::List {
                ordered,
                start,
                items,
            } => self.render_list(*ordered, *start, items),
            Block::Code { language, text } => self.render_codeblock(language.as_deref(), text),
            Block::Table {
                alignments,
                header,
                rows,
            } => self.render_table(alignments, header, rows),
            Block::DefinitionList { items } => self.render_definition_list(items),
            Block::FootnoteDefinition { label, blocks } => {
                self.render_footnote_definition(label, blocks)
            }
            Block::Html { text } => self.render_html_block(text),
            Block::Math { text } => self.render_math_block(text),
            Block::Rule => self.render_rule(),
            Block::Metadata { text } => self.render_metadata_block(text),
        }
    }

    fn separate_from_previous_block(&mut self) {
        if self.needs_newline {
            self.push_line(Line::default());
            self.needs_newline = false;
        }
    }

    fn render_paragraph(&mut self, inlines: &[Inline]) {
        self.separate_from_previous_block();
        self.push_line(Line::default());
        self.needs_newline = false;
        self.render_inlines(inlines, false);
        self.needs_newline = true;
    }

    fn render_heading(&mut self, level: u8, inlines: &[Inline]) {
        self.separate_from_previous_block();
        let style = self.styles.heading(level);
        let content = if self.render.heading.show_prefix {
            format!("{} ", "#".repeat(level as usize))
        } else {
            String::new()
        };
        self.push_line(Line::styled(content, style));
        self.needs_newline = false;
        self.with_inline_style(style, |this| {
            this.render_inlines(inlines, false);
        });
        self.needs_newline = true;
    }

    fn render_blockquote(&mut self, blocks: &[Block]) {
        self.separate_from_previous_block();
        self.line_prefixes
            .push(Span::raw(self.render_cfg.blockquote_prefix.as_str()));
        self.line_styles.push(self.styles.blockquote());
        self.render_blocks(blocks);
        self.line_prefixes.pop();
        self.line_styles.pop();
        self.needs_newline = true;
    }

    fn render_list(
        &mut self,
        ordered: bool,
        start: Option<u64>,
        items: &[crate::tui::ratatui_md::core::ir::ListItem],
    ) {
        if self.list_indices.is_empty() && self.needs_newline {
            self.push_line(Line::default());
        }
        self.list_indices.push(if ordered { start } else { None });

        for item in items {
            self.render_list_item(item);
        }

        self.list_indices.pop();
        self.needs_newline = true;
    }

    fn render_list_item(&mut self, item: &crate::tui::ratatui_md::core::ir::ListItem) {
        self.push_line(Line::default());
        let depth = self.list_indices.len();
        let indent_width = self.render_cfg.list_indent_width as usize;
        let width = (depth - 1) * indent_width + 1;
        let bullet = if self.render_cfg.list_preserve_input_marker {
            item.marker
                .map(|c| c.to_string())
                .unwrap_or_else(|| self.render_cfg.list_bullet.clone())
        } else {
            self.render_cfg.list_bullet.clone()
        };
        let mut task_marker_as_prefix = false;
        if let Some(last_index) = self.list_indices.last_mut() {
            let (span, marker_is_task) = match last_index {
                None => {
                    if self.render.task_list.replace_bullet {
                        if let Some(checked) = item.task_checked {
                            let marker = match self.render.task_list.marker_style {
                                TaskListMarkerStyle::Unicode => {
                                    if checked {
                                        "☑"
                                    } else {
                                        "☐"
                                    }
                                }
                                TaskListMarkerStyle::Ascii => {
                                    if checked {
                                        "[x]"
                                    } else {
                                        "[ ]"
                                    }
                                }
                            };
                            (
                                Span::styled(
                                    format!("{}{} ", " ".repeat(width - 1), marker),
                                    self.styles.task_list_marker(checked),
                                ),
                                true,
                            )
                        } else {
                            (
                                Span::styled(
                                    format!("{}{} ", " ".repeat(width - 1), &bullet),
                                    self.styles.list_marker(),
                                ),
                                false,
                            )
                        }
                    } else {
                        (
                            Span::styled(
                                format!("{}{} ", " ".repeat(width - 1), &bullet),
                                self.styles.list_marker(),
                            ),
                            false,
                        )
                    }
                }
                Some(index) => {
                    *index += 1;
                    (
                        Span::styled(
                            format!("{:width$}. ", *index - 1),
                            self.styles.list_marker(),
                        ),
                        false,
                    )
                }
            };
            self.push_span(span);
            task_marker_as_prefix = marker_is_task;
        }
        if !task_marker_as_prefix && let Some(checked) = item.task_checked {
            let marker = match self.render.task_list.marker_style {
                TaskListMarkerStyle::Unicode => {
                    if checked {
                        "☑"
                    } else {
                        "☐"
                    }
                }
                TaskListMarkerStyle::Ascii => {
                    if checked {
                        "[x]"
                    } else {
                        "[ ]"
                    }
                }
            };
            self.push_span(Span::styled(
                format!("{marker} "),
                self.styles.task_list_marker(checked),
            ));
        }
        self.needs_newline = false;

        self.render_inlines(&item.leading, false);
        for block in &item.blocks {
            self.render_block(block);
        }
    }

    fn render_rule(&mut self) {
        self.separate_from_previous_block();
        self.push_line(Line::from(self.render_cfg.rule_text.as_str()));
        self.needs_newline = true;
    }

    fn render_metadata_block(&mut self, text: &str) {
        self.separate_from_previous_block();
        self.line_styles.push(self.styles.metadata_block());
        self.push_line(Line::from(self.render_cfg.metadata_fence.as_str()));
        if self.render_cfg.metadata_blank_line_after_open {
            self.push_line(Line::default());
        }
        self.in_metadata_block = true;
        self.render_text(text);
        self.push_line(Line::from(self.render_cfg.metadata_fence.as_str()));
        self.line_styles.pop();
        self.in_metadata_block = false;
        self.needs_newline = true;
    }

    fn render_codeblock(&mut self, language: Option<&str>, text: &str) {
        if !self.text.lines.is_empty() {
            self.push_line(Line::default());
        }

        let lang = language.unwrap_or("").trim();
        let lang = if lang.is_empty() { None } else { Some(lang) };

        self.line_styles.push(Style::default());

        let mut code_lines: Vec<Line<'static>> = Vec::new();
        let base = self.styles.code_block();

        if CodeHighlighter::supports_highlight() {
            self.code_highlighter.start(lang.unwrap_or(""));
            for raw in text.split_inclusive('\n') {
                let line = raw.strip_suffix('\n').unwrap_or(raw);
                let spans = self.code_highlighter.highlight_line(line);
                let line =
                    crate::tui::ratatui_md::style::apply::apply_to_owned_str(line, &spans, base);
                code_lines.push(line);
            }
            self.code_highlighter.clear();
        } else {
            for raw in text.split_inclusive('\n') {
                let line = raw.strip_suffix('\n').unwrap_or(raw);
                code_lines.push(Line::styled(line.to_owned(), base));
            }
        }

        if code_lines.is_empty() {
            code_lines.push(Line::styled(String::new(), base));
        }

        let content_width = code_lines.iter().map(line_width).max().unwrap_or_default();

        let padding = 1usize;
        let inner_width = content_width + padding * 2;

        let lang_on_border = if self.render_cfg.code_show_language {
            lang
        } else {
            None
        };

        self.line_styles.push(self.styles.code_fence());
        self.push_line(Line::from(code_top_border(inner_width, lang_on_border)));
        self.line_styles.pop();

        let border_style = self.styles.code_fence();
        for line in code_lines {
            let w = line_width(&line);
            let mut spans: Vec<Span<'static>> = Vec::new();
            spans.push(Span::styled("│".to_string(), border_style));
            spans.push(Span::styled(" ".repeat(padding), base));
            spans.extend(line.spans);
            if w < content_width {
                spans.push(Span::styled(" ".repeat(content_width - w), base));
            }
            spans.push(Span::styled(" ".repeat(padding), base));
            spans.push(Span::styled("│".to_string(), border_style));
            self.push_line(Line::from(spans));
        }

        self.line_styles.push(self.styles.code_fence());
        self.push_line(Line::from(code_bottom_border(inner_width)));
        self.line_styles.pop();

        self.line_styles.pop();
        self.needs_newline = true;
    }

    fn render_table(
        &mut self,
        alignments: &[Alignment],
        header: &[IrTableRow],
        rows: &[IrTableRow],
    ) {
        self.separate_from_previous_block();

        let columns = alignments
            .len()
            .max(header.iter().map(|r| r.cells.len()).max().unwrap_or(0))
            .max(rows.iter().map(|r| r.cells.len()).max().unwrap_or(0));

        let mut col_widths = vec![0usize; columns];

        let header_cells = normalize_table_row(
            &self.styles,
            header.first(),
            columns,
            self.render.link.append_url,
        );
        for (col, cell) in header_cells.iter().enumerate() {
            col_widths[col] = col_widths[col].max(cell.width);
        }

        let normalized_rows = rows
            .iter()
            .map(|r| {
                normalize_table_row(&self.styles, Some(r), columns, self.render.link.append_url)
            })
            .collect_vec();
        for row in &normalized_rows {
            for (col, cell) in row.iter().enumerate() {
                col_widths[col] = col_widths[col].max(cell.width);
            }
        }

        let mut aligns = alignments.to_vec();
        aligns.resize(columns, Alignment::Left);

        self.push_table_border(
            self.render_cfg.table_chars.top_left,
            self.render_cfg.table_chars.top_mid,
            self.render_cfg.table_chars.top_right,
            &col_widths,
        );
        self.push_table_row(&header_cells, &col_widths, &aligns);
        self.push_table_border(
            self.render_cfg.table_chars.mid_left,
            self.render_cfg.table_chars.mid_mid,
            self.render_cfg.table_chars.mid_right,
            &col_widths,
        );
        for row in normalized_rows {
            self.push_table_row(&row, &col_widths, &aligns);
        }
        self.push_table_border(
            self.render_cfg.table_chars.bottom_left,
            self.render_cfg.table_chars.bottom_mid,
            self.render_cfg.table_chars.bottom_right,
            &col_widths,
        );
        self.needs_newline = true;
    }

    fn render_definition_list(&mut self, items: &[DefinitionListItem]) {
        self.separate_from_previous_block();

        for item in items {
            self.push_line(Line::default());
            self.needs_newline = false;
            self.with_inline_style(self.styles.definition_list_term(), |this| {
                this.render_inlines(&item.term, false);
            });
            self.hard_break();

            self.line_prefixes
                .push(Span::raw(self.render_cfg.definition_list_indent.as_str()));
            let mut first = true;
            for block in &item.definition {
                match (first, block) {
                    (true, Block::Paragraph(inlines)) => {
                        self.needs_newline = false;
                        self.render_inlines(inlines, false);
                        self.needs_newline = true;
                    }
                    _ => self.render_block(block),
                }
                first = false;
            }
            self.line_prefixes.pop();
            self.needs_newline = true;
        }
    }

    fn render_footnote_definition(&mut self, label: &str, blocks: &[Block]) {
        self.separate_from_previous_block();

        self.push_line(Line::default());
        self.push_span(Span::styled(
            self.render_cfg
                .footnote_definition_format
                .replace("{label}", label),
            self.styles.footnote_label(),
        ));
        self.needs_newline = false;

        self.line_prefixes
            .push(Span::raw(self.render_cfg.footnote_indent.as_str()));
        let mut first = true;
        for block in blocks {
            match (first, block) {
                (true, Block::Paragraph(inlines)) => {
                    self.render_inlines(inlines, false);
                    self.needs_newline = true;
                }
                _ => self.render_block(block),
            }
            first = false;
        }
        self.line_prefixes.pop();
        self.needs_newline = true;
    }

    fn render_html_block(&mut self, text: &str) {
        self.separate_from_previous_block();
        self.push_line(Line::default());
        self.needs_newline = false;
        self.render_text_with_style(text, self.styles.html_block(), false);
        self.needs_newline = true;
    }

    fn render_math_block(&mut self, text: &str) {
        if !self.text.lines.is_empty() {
            self.push_line(Line::default());
        }
        self.line_styles.push(self.styles.inline_code());
        self.needs_newline = false;
        self.render_text(text);
        self.line_styles.pop();
        self.needs_newline = true;
    }

    fn render_inlines(&mut self, inlines: &[Inline], in_table_cell: bool) {
        let policy = InlineRenderPolicy {
            append_url: self.render.link.append_url,
            link_url_format: self.render_cfg.link_url_format.as_str(),
            break_mode: if in_table_cell {
                InlineBreakMode::TableCell
            } else {
                InlineBreakMode::Normal {
                    in_metadata_block: self.in_metadata_block,
                }
            },
            tag: InlineStyleMode::Styled,
            code: InlineStyleMode::Styled,
            footnote_reference: InlineStyleMode::Styled,
            footnote_reference_format: self.render_cfg.footnote_reference_format.as_str(),
            html: InlineStyleMode::Styled,
            link_dest: InlineStyleMode::Styled,
            math: InlineStyleMode::Styled,
        };

        let styles = self.styles.clone();
        let mut inline_styles = std::mem::take(&mut self.inline_styles);
        {
            let mut sink = RatatuiInlineSink {
                renderer: self,
                in_table_cell,
            };
            render_inline_inlines(&mut sink, &styles, &mut inline_styles, inlines, policy);
        }
        self.inline_styles = inline_styles;
    }

    fn render_text(&mut self, text: &str) {
        if self.code_highlighter.is_active() {
            let base = self.styles.code_block();
            for raw in text.split_inclusive('\n') {
                let line = raw.strip_suffix('\n').unwrap_or(raw);
                let spans = self.code_highlighter.highlight_line(line);
                let line =
                    crate::tui::ratatui_md::style::apply::apply_to_owned_str(line, &spans, base);
                self.text.push_line(line);
            }
            self.needs_newline = false;
            return;
        }

        self.render_text_with_style(text, self.current_inline_style(), false);
    }

    fn render_text_with_style(&mut self, text: &str, style: Style, in_table_cell: bool) {
        if in_table_cell {
            for span in super::table_cell::spans_for_text(text, style) {
                self.push_span(span);
            }
            self.needs_newline = false;
            return;
        }

        for (position, line) in text.lines().with_position() {
            if self.needs_newline {
                self.push_line(Line::default());
                self.needs_newline = false;
            }
            if matches!(position, Position::Middle | Position::Last) {
                self.push_line(Line::default());
            }
            self.push_span(Span::styled(line.to_owned(), style));
        }
        self.needs_newline = false;
    }

    fn current_inline_style(&self) -> Style {
        self.inline_styles.last().copied().unwrap_or_default()
    }

    fn with_inline_style<F: FnOnce(&mut Self)>(&mut self, style: Style, f: F) {
        crate::tui::ratatui_md::style::stack::push_patched(&mut self.inline_styles, style);
        f(self);
        crate::tui::ratatui_md::style::stack::pop(&mut self.inline_styles);
    }

    fn hard_break(&mut self) {
        self.push_line(Line::default());
    }

    fn push_table_border(&mut self, left: char, mid: char, right: char, col_widths: &[usize]) {
        let pad = self.render_cfg.table_cell_padding as usize;
        let horizontal = self.render_cfg.table_chars.horizontal;
        let mut out = String::new();
        out.push(left);
        for (idx, width) in col_widths.iter().enumerate() {
            if idx > 0 {
                out.push(mid);
            }
            out.extend(std::iter::repeat_n(horizontal, width + 2 * pad));
        }
        out.push(right);
        self.push_line(Line::from(out));
    }

    fn push_table_row(
        &mut self,
        row: &[TableCell<'a>],
        col_widths: &[usize],
        alignments: &[Alignment],
    ) {
        let pad = self.render_cfg.table_cell_padding as usize;
        let vertical = self.render_cfg.table_chars.vertical;
        let mut spans: Vec<Span<'a>> = Vec::new();
        spans.push(Span::raw(vertical.to_string()));

        for (col, col_width) in col_widths.iter().copied().enumerate() {
            let cell = row.get(col).cloned().unwrap_or_default();
            let alignment = alignments.get(col).copied().unwrap_or(Alignment::Left);
            let (left_pad, right_pad) = cell_padding(alignment, col_width, cell.width);

            if pad > 0 {
                spans.push(Span::raw(" ".repeat(pad)));
            }
            if left_pad > 0 {
                spans.push(Span::raw(" ".repeat(left_pad)));
            }
            spans.extend(cell.spans);
            if right_pad > 0 {
                spans.push(Span::raw(" ".repeat(right_pad)));
            }
            if pad > 0 {
                spans.push(Span::raw(" ".repeat(pad)));
            }
            spans.push(Span::raw(vertical.to_string()));
        }

        self.push_line(Line::from(spans));
    }

    fn push_line(&mut self, line: Line<'a>) {
        let style = self.line_styles.last().copied().unwrap_or_default();
        let mut line = line.patch_style(style);

        let line_prefixes = self.line_prefixes.iter().cloned().collect_vec();
        let has_prefixes = !line_prefixes.is_empty();
        if has_prefixes {
            line.spans.insert(0, " ".into());
        }
        for prefix in line_prefixes.iter().rev().cloned() {
            line.spans.insert(0, prefix);
        }
        self.text.lines.push(line);
    }

    fn push_span(&mut self, span: Span<'a>) {
        if let Some(line) = self.text.lines.last_mut() {
            line.push_span(span);
        } else {
            self.push_line(Line::from(vec![span]));
        }
    }
}

fn cell_padding(alignment: Alignment, col_width: usize, cell_width: usize) -> (usize, usize) {
    let extra = col_width.saturating_sub(cell_width);
    match alignment {
        Alignment::None => (0, extra),
        Alignment::Left => (0, extra),
        Alignment::Right => (extra, 0),
        Alignment::Center => {
            let left = extra / 2;
            (left, extra - left)
        }
    }
}

fn line_width(line: &Line<'_>) -> usize {
    line.spans.iter().map(|s| s.content.as_ref().width()).sum()
}

fn truncate_to_width(s: &str, max_width: usize) -> String {
    use unicode_width::UnicodeWidthChar;

    if s.width() <= max_width {
        return s.to_owned();
    }

    let mut out = String::new();
    let mut w = 0usize;
    for ch in s.chars() {
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0);
        if w + cw > max_width {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out
}

fn code_top_border(inner_width: usize, lang: Option<&str>) -> String {
    let horizontal = '─';
    let mut out = String::new();
    out.push('╭');

    if let Some(lang) = lang {
        let label = format!(" {lang} ");
        let label = truncate_to_width(&label, inner_width.saturating_sub(2));
        if !label.is_empty() && inner_width >= 2 {
            out.push(horizontal);
            out.push_str(&label);
            out.push(horizontal);

            let used = 1 + label.width() + 1;
            out.extend(std::iter::repeat_n(
                horizontal,
                inner_width.saturating_sub(used),
            ));
        } else {
            out.extend(std::iter::repeat_n(horizontal, inner_width));
        }
    } else {
        out.extend(std::iter::repeat_n(horizontal, inner_width));
    }

    out.push('╮');
    out
}

fn code_bottom_border(inner_width: usize) -> String {
    let horizontal = '─';
    let mut out = String::new();
    out.push('╰');
    out.extend(std::iter::repeat_n(horizontal, inner_width));
    out.push('╯');
    out
}

fn normalize_table_row<'a>(
    styles: &impl RenderStyleSheet,
    row: Option<&IrTableRow>,
    columns: usize,
    append_url: bool,
) -> Vec<TableCell<'a>> {
    let render_cfg = crate::tui::ratatui_md::config::toml::resolved_render_config();
    let mut cells = Vec::with_capacity(columns);
    for col in 0..columns {
        let inlines = row
            .and_then(|r| r.cells.get(col))
            .map(|c| c.inlines.as_slice())
            .unwrap_or(&[]);
        let mut spans = Vec::new();
        let mut inline_styles = Vec::new();
        let mut sink = TableCellSink { spans: &mut spans };
        let policy = InlineRenderPolicy {
            append_url,
            link_url_format: render_cfg.link_url_format.as_str(),
            break_mode: InlineBreakMode::TableCell,
            tag: InlineStyleMode::Raw,
            code: InlineStyleMode::Raw,
            footnote_reference: InlineStyleMode::Raw,
            footnote_reference_format: render_cfg.footnote_reference_format.as_str(),
            html: InlineStyleMode::Raw,
            link_dest: InlineStyleMode::Raw,
            math: InlineStyleMode::Raw,
        };
        render_inline_inlines(&mut sink, styles, &mut inline_styles, inlines, policy);
        trim_table_cell(&mut spans);
        let width = spans
            .iter()
            .map(|s| UnicodeWidthStr::width(s.content.as_ref()))
            .sum();
        cells.push(TableCell { spans, width });
    }
    cells
}

fn trim_table_cell(spans: &mut Vec<Span<'_>>) {
    loop {
        let Some(first) = spans.first_mut() else {
            break;
        };
        let trimmed = first.content.trim_start_matches([' ', '\t']);
        if trimmed.len() == first.content.len() {
            break;
        }
        if trimmed.is_empty() {
            spans.remove(0);
            continue;
        }
        first.content = trimmed.to_string().into();
        break;
    }

    loop {
        let Some(last) = spans.last_mut() else {
            break;
        };
        let trimmed = last.content.trim_end_matches([' ', '\t']);
        if trimmed.len() == last.content.len() {
            break;
        }
        if trimmed.is_empty() {
            spans.pop();
            continue;
        }
        last.content = trimmed.to_string().into();
        break;
    }
}
