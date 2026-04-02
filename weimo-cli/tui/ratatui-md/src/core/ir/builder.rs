use std::ops::Range;

use pulldown_cmark::{Alignment, CodeBlockKind, CowStr, Event, Tag, TagEnd};

use crate::tui::ratatui_md::style::sheet::RenderStyleSheet;

use super::{Block, DefinitionListItem, Document, Inline, ListItem, TableCell, TableRow};

mod heading;
mod html;
mod list;

pub(crate) fn build_document_from_events<'a, S: RenderStyleSheet>(
    events: &[(Event<'a>, Range<usize>)],
    source: &'a str,
    styles: &S,
) -> Document {
    build_document(events.iter().cloned(), source, styles)
}

enum InlineFrame {
    Emphasis(Vec<Inline>),
    Strong(Vec<Inline>),
    Strikethrough(Vec<Inline>),
    Subscript(Vec<Inline>),
    Superscript(Vec<Inline>),
    Link {
        dest: String,
        children: Vec<Inline>,
    },
    Image {
        dest: String,
        title: Option<String>,
        alt: Vec<Inline>,
    },
}

enum Ctx {
    Document {
        blocks: Vec<Block>,
        implicit: Vec<Inline>,
        footnotes: Vec<Block>,
    },
    BlockQuote {
        blocks: Vec<Block>,
        implicit: Vec<Inline>,
    },
    List {
        ordered: bool,
        start: Option<u64>,
        items: Vec<ListItem>,
    },
    Item {
        marker: Option<char>,
        task_checked: Option<bool>,
        blocks: Vec<Block>,
        leading: Vec<Inline>,
    },
    Paragraph {
        inlines: Vec<Inline>,
    },
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    CodeBlock {
        language: Option<String>,
        text: String,
    },
    MetadataBlock {
        text: String,
    },
    FootnoteDefinition {
        label: String,
        blocks: Vec<Block>,
        implicit: Vec<Inline>,
    },
    DefinitionList {
        items: Vec<DefinitionListItem>,
        pending_term: Option<Vec<Inline>>,
    },
    DefinitionListTitle {
        inlines: Vec<Inline>,
    },
    DefinitionListDefinition {
        blocks: Vec<Block>,
        implicit: Vec<Inline>,
    },
    HtmlBlock {
        text: String,
    },
    Table {
        alignments: Vec<Alignment>,
        in_head: bool,
        header: Vec<TableCell>,
        rows: Vec<Vec<TableCell>>,
        current_row: Vec<TableCell>,
    },
    TableCell {
        inlines: Vec<Inline>,
    },
}

pub(crate) fn build_document<'a, I, S: RenderStyleSheet>(
    iter: I,
    source: &'a str,
    _styles: &S,
) -> Document
where
    I: Iterator<Item = (Event<'a>, Range<usize>)>,
{
    let mut ctx_stack: Vec<Ctx> = vec![Ctx::Document {
        blocks: Vec::new(),
        implicit: Vec::new(),
        footnotes: Vec::new(),
    }];
    let mut inline_stack: Vec<InlineFrame> = Vec::new();

    for (event, range) in iter {
        match event {
            Event::Start(tag) => start_tag(tag, range, source, &mut ctx_stack, &mut inline_stack),
            Event::End(tag) => end_tag(tag, &mut ctx_stack, &mut inline_stack),
            Event::Text(text) => push_text(text, &mut ctx_stack, &mut inline_stack),
            Event::Code(code) => push_inline(
                Inline::Code(code.to_string()),
                &mut ctx_stack,
                &mut inline_stack,
            ),
            Event::SoftBreak => push_break(false, &mut ctx_stack, &mut inline_stack),
            Event::HardBreak => push_break(true, &mut ctx_stack, &mut inline_stack),
            Event::Rule => {
                flush_implicit(&mut ctx_stack);
                push_block(Block::Rule, &mut ctx_stack);
            }
            Event::TaskListMarker(checked) => set_task_marker(checked, &mut ctx_stack),
            Event::Html(html) | Event::InlineHtml(html) => {
                let s = html::strip_html_tags(html.as_ref());
                if !s.is_empty() {
                    push_inline(Inline::Html(s), &mut ctx_stack, &mut inline_stack);
                }
            }
            Event::FootnoteReference(label) => push_inline(
                Inline::FootnoteReference(label.to_string()),
                &mut ctx_stack,
                &mut inline_stack,
            ),
            Event::InlineMath(math) => push_inline(
                Inline::Math(math.to_string()),
                &mut ctx_stack,
                &mut inline_stack,
            ),
            Event::DisplayMath(math) => {
                finish_top(&mut ctx_stack, &mut inline_stack);
                flush_implicit(&mut ctx_stack);
                push_block(
                    Block::Math {
                        text: math.to_string(),
                    },
                    &mut ctx_stack,
                );
            }
        }
    }

    while ctx_stack.len() > 1 {
        finish_top(&mut ctx_stack, &mut inline_stack);
    }
    flush_implicit(&mut ctx_stack);

    let Ctx::Document {
        mut blocks,
        mut footnotes,
        ..
    } = ctx_stack.pop().unwrap()
    else {
        unreachable!()
    };

    if !footnotes.is_empty() {
        blocks.push(Block::Heading {
            level: 2,
            inlines: vec![Inline::Text("Footnotes".to_string())],
        });
        blocks.append(&mut footnotes);
    }

    Document { blocks }
}

fn start_tag(
    tag: Tag<'_>,
    range: Range<usize>,
    source: &str,
    ctx_stack: &mut Vec<Ctx>,
    inline_stack: &mut Vec<InlineFrame>,
) {
    match tag {
        Tag::Paragraph => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::Paragraph {
                inlines: Vec::new(),
            });
        }
        Tag::Heading {
            level,
            id: _,
            classes: _,
            attrs: _,
        } => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::Heading {
                level: heading::heading_level(level),
                inlines: Vec::new(),
            });
        }
        Tag::BlockQuote(_kind) => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::BlockQuote {
                blocks: Vec::new(),
                implicit: Vec::new(),
            });
        }
        Tag::List(start) => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::List {
                ordered: start.is_some(),
                start,
                items: Vec::new(),
            });
        }
        Tag::Item => {
            flush_implicit(ctx_stack);
            let marker = if list::current_list_is_unordered(ctx_stack) {
                list::detect_unordered_list_marker(source, range.start)
            } else {
                None
            };
            ctx_stack.push(Ctx::Item {
                marker,
                task_checked: None,
                blocks: Vec::new(),
                leading: Vec::new(),
            });
        }
        Tag::CodeBlock(kind) => {
            flush_implicit(ctx_stack);
            let language = match kind {
                CodeBlockKind::Fenced(lang) => {
                    let s = lang.as_ref().trim().to_string();
                    (!s.is_empty()).then_some(s)
                }
                CodeBlockKind::Indented => None,
            };
            ctx_stack.push(Ctx::CodeBlock {
                language,
                text: String::new(),
            });
        }
        Tag::Table(alignments) => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::Table {
                alignments,
                in_head: false,
                header: Vec::new(),
                rows: Vec::new(),
                current_row: Vec::new(),
            });
        }
        Tag::TableHead => {
            if let Some(Ctx::Table {
                in_head,
                current_row,
                ..
            }) = ctx_stack.last_mut()
            {
                *in_head = true;
                *current_row = Vec::new();
            }
        }
        Tag::TableRow => {
            if let Some(Ctx::Table { current_row, .. }) = table_ctx_mut(ctx_stack) {
                *current_row = Vec::new();
            }
        }
        Tag::TableCell => ctx_stack.push(Ctx::TableCell {
            inlines: Vec::new(),
        }),
        Tag::Emphasis => inline_stack.push(InlineFrame::Emphasis(Vec::new())),
        Tag::Strong => inline_stack.push(InlineFrame::Strong(Vec::new())),
        Tag::Strikethrough => inline_stack.push(InlineFrame::Strikethrough(Vec::new())),
        Tag::Subscript => inline_stack.push(InlineFrame::Subscript(Vec::new())),
        Tag::Superscript => inline_stack.push(InlineFrame::Superscript(Vec::new())),
        Tag::Link { dest_url, .. } => inline_stack.push(InlineFrame::Link {
            dest: dest_url.to_string(),
            children: Vec::new(),
        }),
        Tag::MetadataBlock(_) => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::MetadataBlock {
                text: String::new(),
            });
        }
        Tag::HtmlBlock => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::HtmlBlock {
                text: String::new(),
            });
        }
        Tag::Image {
            dest_url, title, ..
        } => {
            let title = {
                let s = title.to_string();
                (!s.is_empty()).then_some(s)
            };
            inline_stack.push(InlineFrame::Image {
                dest: dest_url.to_string(),
                title,
                alt: Vec::new(),
            });
        }
        Tag::FootnoteDefinition(label) => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::FootnoteDefinition {
                label: label.to_string(),
                blocks: Vec::new(),
                implicit: Vec::new(),
            });
        }
        Tag::DefinitionList => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::DefinitionList {
                items: Vec::new(),
                pending_term: None,
            });
        }
        Tag::DefinitionListTitle => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::DefinitionListTitle {
                inlines: Vec::new(),
            });
        }
        Tag::DefinitionListDefinition => {
            flush_implicit(ctx_stack);
            ctx_stack.push(Ctx::DefinitionListDefinition {
                blocks: Vec::new(),
                implicit: Vec::new(),
            });
        }
    }
}

fn end_tag(tag: TagEnd, ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    match tag {
        TagEnd::Paragraph => finish_paragraph(ctx_stack, inline_stack),
        TagEnd::Heading(_) => finish_heading(ctx_stack, inline_stack),
        TagEnd::BlockQuote(_) => finish_blockquote(ctx_stack, inline_stack),
        TagEnd::List(_) => finish_list(ctx_stack, inline_stack),
        TagEnd::Item => finish_item(ctx_stack, inline_stack),
        TagEnd::CodeBlock => finish_codeblock(ctx_stack, inline_stack),
        TagEnd::Table => finish_table(ctx_stack, inline_stack),
        TagEnd::TableHead => {
            if let Some(Ctx::Table {
                in_head,
                header,
                current_row,
                ..
            }) = ctx_stack.last_mut()
            {
                if header.is_empty() && !current_row.is_empty() {
                    *header = std::mem::take(current_row);
                }
                *in_head = false;
            }
        }
        TagEnd::TableRow => finish_table_row(ctx_stack, inline_stack),
        TagEnd::TableCell => finish_table_cell(ctx_stack, inline_stack),
        TagEnd::Emphasis => finish_inline_frame(inline_stack, InlineFrameKind::Emphasis, ctx_stack),
        TagEnd::Strong => finish_inline_frame(inline_stack, InlineFrameKind::Strong, ctx_stack),
        TagEnd::Strikethrough => {
            finish_inline_frame(inline_stack, InlineFrameKind::Strikethrough, ctx_stack)
        }
        TagEnd::Subscript => {
            finish_inline_frame(inline_stack, InlineFrameKind::Subscript, ctx_stack)
        }
        TagEnd::Superscript => {
            finish_inline_frame(inline_stack, InlineFrameKind::Superscript, ctx_stack)
        }
        TagEnd::Link => finish_inline_frame(inline_stack, InlineFrameKind::Link, ctx_stack),
        TagEnd::Image => finish_inline_frame(inline_stack, InlineFrameKind::Image, ctx_stack),
        TagEnd::MetadataBlock(_) => finish_metadata_block(ctx_stack, inline_stack),
        TagEnd::FootnoteDefinition => finish_footnote_definition(ctx_stack, inline_stack),
        TagEnd::DefinitionList => finish_definition_list(ctx_stack, inline_stack),
        TagEnd::DefinitionListTitle => finish_definition_list_title(ctx_stack, inline_stack),
        TagEnd::DefinitionListDefinition => {
            finish_definition_list_definition(ctx_stack, inline_stack)
        }
        TagEnd::HtmlBlock => finish_html_block(ctx_stack, inline_stack),
    }
}

fn push_text(text: CowStr<'_>, ctx_stack: &mut [Ctx], inline_stack: &mut [InlineFrame]) {
    if let Some(Ctx::CodeBlock { text: buf, .. }) = ctx_stack.last_mut() {
        buf.push_str(text.as_ref());
        return;
    }
    if let Some(Ctx::MetadataBlock { text: buf }) = ctx_stack.last_mut() {
        buf.push_str(text.as_ref());
        return;
    }
    if let Some(Ctx::HtmlBlock { text: buf }) = ctx_stack.last_mut() {
        buf.push_str(text.as_ref());
        return;
    }
    for inline in super::split_text_into_inlines_with_tags(text.as_ref()) {
        push_inline(inline, ctx_stack, inline_stack);
    }
}

fn push_break(is_hard: bool, ctx_stack: &mut [Ctx], inline_stack: &mut [InlineFrame]) {
    if let Some(Ctx::CodeBlock { text, .. }) = ctx_stack.last_mut() {
        text.push('\n');
        return;
    }
    if let Some(Ctx::MetadataBlock { text }) = ctx_stack.last_mut() {
        text.push('\n');
        return;
    }
    if let Some(Ctx::HtmlBlock { text }) = ctx_stack.last_mut() {
        text.push('\n');
        return;
    }
    push_inline(
        if is_hard {
            Inline::HardBreak
        } else {
            Inline::SoftBreak
        },
        ctx_stack,
        inline_stack,
    );
}

fn push_inline(inline: Inline, ctx_stack: &mut [Ctx], inline_stack: &mut [InlineFrame]) {
    if let Some(top) = inline_stack.last_mut() {
        match top {
            InlineFrame::Emphasis(children)
            | InlineFrame::Strong(children)
            | InlineFrame::Strikethrough(children)
            | InlineFrame::Subscript(children)
            | InlineFrame::Superscript(children) => children.push(inline),
            InlineFrame::Link { children, .. } => children.push(inline),
            InlineFrame::Image { alt, .. } => alt.push(inline),
        }
        return;
    }

    if let Some(target) = inline_target_mut(ctx_stack) {
        target.push(inline);
    }
}

fn inline_target_mut(ctx_stack: &mut [Ctx]) -> Option<&mut Vec<Inline>> {
    match ctx_stack.last_mut()? {
        Ctx::Paragraph { inlines } => Some(inlines),
        Ctx::Heading { inlines, .. } => Some(inlines),
        Ctx::TableCell { inlines } => Some(inlines),
        Ctx::Item { leading, .. } => Some(leading),
        Ctx::BlockQuote { implicit, .. } => Some(implicit),
        Ctx::Document { implicit, .. } => Some(implicit),
        Ctx::FootnoteDefinition { implicit, .. } => Some(implicit),
        Ctx::DefinitionListTitle { inlines } => Some(inlines),
        Ctx::DefinitionListDefinition { implicit, .. } => Some(implicit),
        _ => None,
    }
}

fn push_block(block: Block, ctx_stack: &mut [Ctx]) {
    match ctx_stack.last_mut() {
        Some(Ctx::Document { blocks, .. }) => blocks.push(block),
        Some(Ctx::BlockQuote { blocks, .. }) => blocks.push(block),
        Some(Ctx::Item { blocks, .. }) => blocks.push(block),
        Some(Ctx::FootnoteDefinition { blocks, .. }) => blocks.push(block),
        Some(Ctx::DefinitionListDefinition { blocks, .. }) => blocks.push(block),
        _ => {}
    }
}

fn flush_implicit(ctx_stack: &mut [Ctx]) {
    match ctx_stack.last_mut() {
        Some(Ctx::Document {
            blocks, implicit, ..
        })
        | Some(Ctx::BlockQuote { blocks, implicit })
        | Some(Ctx::FootnoteDefinition {
            blocks, implicit, ..
        })
        | Some(Ctx::DefinitionListDefinition { blocks, implicit }) => {
            if !implicit.is_empty() {
                blocks.push(Block::Paragraph(std::mem::take(implicit)));
            }
        }
        _ => {}
    }
}

fn finish_paragraph(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_inline_stack(ctx_stack, inline_stack);
    let Some(Ctx::Paragraph { inlines }) = ctx_stack.pop() else {
        return;
    };
    push_block(Block::Paragraph(inlines), ctx_stack);
}

fn finish_heading(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_inline_stack(ctx_stack, inline_stack);
    let Some(Ctx::Heading { level, inlines }) = ctx_stack.pop() else {
        return;
    };
    push_block(Block::Heading { level, inlines }, ctx_stack);
}

fn finish_blockquote(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_top(ctx_stack, inline_stack);
    let Some(Ctx::BlockQuote {
        mut blocks,
        mut implicit,
    }) = ctx_stack.pop()
    else {
        return;
    };
    if !implicit.is_empty() {
        blocks.push(Block::Paragraph(std::mem::take(&mut implicit)));
    }
    push_block(Block::Quote(blocks), ctx_stack);
}

fn finish_list(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_top(ctx_stack, inline_stack);
    let Some(Ctx::List {
        ordered,
        start,
        items,
    }) = ctx_stack.pop()
    else {
        return;
    };
    push_block(
        Block::List {
            ordered,
            start,
            items,
        },
        ctx_stack,
    );
}

fn finish_item(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_top(ctx_stack, inline_stack);
    let Some(Ctx::Item {
        marker,
        task_checked,
        blocks,
        leading,
    }) = ctx_stack.pop()
    else {
        return;
    };
    if let Some(Ctx::List { items, .. }) = ctx_stack.last_mut() {
        items.push(ListItem {
            marker,
            task_checked,
            leading,
            blocks,
        });
    }
}

fn finish_codeblock(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_inline_stack(ctx_stack, inline_stack);
    let Some(Ctx::CodeBlock { language, text }) = ctx_stack.pop() else {
        return;
    };
    push_block(Block::Code { language, text }, ctx_stack);
}

fn finish_metadata_block(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_inline_stack(ctx_stack, inline_stack);
    let Some(Ctx::MetadataBlock { text }) = ctx_stack.pop() else {
        return;
    };
    push_block(Block::Metadata { text }, ctx_stack);
}

fn finish_html_block(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_inline_stack(ctx_stack, inline_stack);
    let Some(Ctx::HtmlBlock { text }) = ctx_stack.pop() else {
        return;
    };
    let text = html::strip_html_tags(&text);
    if !text.is_empty() {
        push_block(Block::Html { text }, ctx_stack);
    }
}

fn finish_footnote_definition(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_top(ctx_stack, inline_stack);
    let Some(Ctx::FootnoteDefinition {
        label,
        mut blocks,
        mut implicit,
    }) = ctx_stack.pop()
    else {
        return;
    };
    if !implicit.is_empty() {
        blocks.push(Block::Paragraph(std::mem::take(&mut implicit)));
    }
    let def = Block::FootnoteDefinition { label, blocks };
    for ctx in ctx_stack.iter_mut().rev() {
        if let Ctx::Document { footnotes, .. } = ctx {
            footnotes.push(def);
            return;
        }
    }
}

fn finish_definition_list(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_top(ctx_stack, inline_stack);
    let Some(Ctx::DefinitionList { items, .. }) = ctx_stack.pop() else {
        return;
    };
    push_block(Block::DefinitionList { items }, ctx_stack);
}

fn finish_definition_list_title(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_inline_stack(ctx_stack, inline_stack);
    let Some(Ctx::DefinitionListTitle { inlines }) = ctx_stack.pop() else {
        return;
    };
    let Some(Ctx::DefinitionList { pending_term, .. }) = ctx_stack.last_mut() else {
        return;
    };
    *pending_term = Some(inlines);
}

fn finish_definition_list_definition(
    ctx_stack: &mut Vec<Ctx>,
    inline_stack: &mut Vec<InlineFrame>,
) {
    finish_top(ctx_stack, inline_stack);
    let Some(Ctx::DefinitionListDefinition {
        mut blocks,
        mut implicit,
    }) = ctx_stack.pop()
    else {
        return;
    };
    if !implicit.is_empty() {
        blocks.push(Block::Paragraph(std::mem::take(&mut implicit)));
    }

    let Some(Ctx::DefinitionList {
        items,
        pending_term,
    }) = ctx_stack.last_mut()
    else {
        return;
    };

    let term = pending_term.take().unwrap_or_default();
    items.push(DefinitionListItem {
        term,
        definition: blocks,
    });
}

fn finish_table(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_top(ctx_stack, inline_stack);
    let Some(Ctx::Table {
        alignments,
        header,
        rows,
        ..
    }) = ctx_stack.pop()
    else {
        return;
    };
    let header = if header.is_empty() {
        Vec::new()
    } else {
        vec![TableRow { cells: header }]
    };
    let rows = rows
        .into_iter()
        .map(|cells| TableRow { cells })
        .collect::<Vec<_>>();
    push_block(
        Block::Table {
            alignments,
            header,
            rows,
        },
        ctx_stack,
    );
}

fn finish_table_row(ctx_stack: &mut [Ctx], inline_stack: &mut Vec<InlineFrame>) {
    finish_inline_stack(ctx_stack, inline_stack);
    let Some(Ctx::Table {
        in_head,
        header,
        rows,
        current_row,
        ..
    }) = table_ctx_mut(ctx_stack)
    else {
        return;
    };
    let row = std::mem::take(current_row);
    if *in_head {
        *header = row;
    } else {
        rows.push(row);
    }
}

fn finish_table_cell(ctx_stack: &mut Vec<Ctx>, inline_stack: &mut Vec<InlineFrame>) {
    finish_inline_stack(ctx_stack, inline_stack);
    let Some(Ctx::TableCell { inlines }) = ctx_stack.pop() else {
        return;
    };
    if let Some(Ctx::Table { current_row, .. }) = table_ctx_mut(ctx_stack) {
        current_row.push(TableCell { inlines });
    }
}

fn finish_top(ctx_stack: &mut [Ctx], inline_stack: &mut Vec<InlineFrame>) {
    let needs_flush = matches!(
        ctx_stack.last(),
        Some(
            Ctx::Item { .. }
                | Ctx::BlockQuote { .. }
                | Ctx::Document { .. }
                | Ctx::FootnoteDefinition { .. }
                | Ctx::DefinitionListDefinition { .. }
        )
    );
    if needs_flush {
        flush_implicit(ctx_stack);
    }
    finish_inline_stack(ctx_stack, inline_stack);
}

fn finish_inline_stack(ctx_stack: &mut [Ctx], inline_stack: &mut Vec<InlineFrame>) {
    while let Some(frame) = inline_stack.pop() {
        let inline = match frame {
            InlineFrame::Emphasis(children) => Inline::Emphasis(children),
            InlineFrame::Strong(children) => Inline::Strong(children),
            InlineFrame::Strikethrough(children) => Inline::Strikethrough(children),
            InlineFrame::Subscript(children) => Inline::Subscript(children),
            InlineFrame::Superscript(children) => Inline::Superscript(children),
            InlineFrame::Link { dest, children } => Inline::Link { dest, children },
            InlineFrame::Image { dest, title, alt } => Inline::Image { dest, title, alt },
        };
        push_inline(inline, ctx_stack, inline_stack);
    }
}

enum InlineFrameKind {
    Emphasis,
    Strong,
    Strikethrough,
    Subscript,
    Superscript,
    Link,
    Image,
}

fn finish_inline_frame(
    inline_stack: &mut Vec<InlineFrame>,
    expected: InlineFrameKind,
    ctx_stack: &mut [Ctx],
) {
    let Some(frame) = inline_stack.pop() else {
        return;
    };
    let inline = match (expected, frame) {
        (InlineFrameKind::Emphasis, InlineFrame::Emphasis(children)) => Inline::Emphasis(children),
        (InlineFrameKind::Strong, InlineFrame::Strong(children)) => Inline::Strong(children),
        (InlineFrameKind::Strikethrough, InlineFrame::Strikethrough(children)) => {
            Inline::Strikethrough(children)
        }
        (InlineFrameKind::Subscript, InlineFrame::Subscript(children)) => {
            Inline::Subscript(children)
        }
        (InlineFrameKind::Superscript, InlineFrame::Superscript(children)) => {
            Inline::Superscript(children)
        }
        (InlineFrameKind::Link, InlineFrame::Link { dest, children }) => {
            Inline::Link { dest, children }
        }
        (InlineFrameKind::Image, InlineFrame::Image { dest, title, alt }) => {
            Inline::Image { dest, title, alt }
        }
        (_, other) => {
            inline_stack.push(other);
            return;
        }
    };
    push_inline(inline, ctx_stack, inline_stack);
}

fn set_task_marker(checked: bool, ctx_stack: &mut [Ctx]) {
    for ctx in ctx_stack.iter_mut().rev() {
        if let Ctx::Item { task_checked, .. } = ctx {
            *task_checked = Some(checked);
            return;
        }
    }
}

fn table_ctx_mut(ctx_stack: &mut [Ctx]) -> Option<&mut Ctx> {
    for ctx in ctx_stack.iter_mut().rev() {
        if matches!(ctx, Ctx::Table { .. }) {
            return Some(ctx);
        }
    }
    None
}
