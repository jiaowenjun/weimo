use ratatui::style::Style;
use ratatui::text::Span;

use crate::tui::ratatui_md::core::ir::Inline;
use crate::tui::ratatui_md::style::sheet::RenderStyleSheet;

#[derive(Clone, Copy, Debug)]
pub(crate) enum InlineBreakMode {
    Normal { in_metadata_block: bool },
    TableCell,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum InlineStyleMode {
    Styled,
    Raw,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct InlineRenderPolicy {
    pub append_url: bool,
    pub link_url_format: &'static str,
    pub break_mode: InlineBreakMode,
    pub tag: InlineStyleMode,
    pub code: InlineStyleMode,
    pub footnote_reference: InlineStyleMode,
    pub footnote_reference_format: &'static str,
    pub html: InlineStyleMode,
    pub link_dest: InlineStyleMode,
    pub math: InlineStyleMode,
}

pub(crate) trait InlineSink<'a> {
    fn push_span(&mut self, span: Span<'a>);
    fn hard_break(&mut self);
    fn render_text_with_style(&mut self, text: &str, style: Style);
}

pub(crate) fn render_inlines<'a, S, Sink>(
    sink: &mut Sink,
    styles: &S,
    inline_styles: &mut Vec<Style>,
    inlines: &[Inline],
    policy: InlineRenderPolicy,
) where
    S: RenderStyleSheet,
    Sink: InlineSink<'a>,
{
    for inline in inlines {
        render_inline(sink, styles, inline_styles, inline, policy);
    }
}

fn render_inline<'a, S, Sink>(
    sink: &mut Sink,
    styles: &S,
    inline_styles: &mut Vec<Style>,
    inline: &Inline,
    policy: InlineRenderPolicy,
) where
    S: RenderStyleSheet,
    Sink: InlineSink<'a>,
{
    let current_style = inline_styles.last().copied().unwrap_or_default();
    match inline {
        Inline::Text(s) => sink.render_text_with_style(s, current_style),
        Inline::Tag { raw, .. } => match policy.tag {
            InlineStyleMode::Styled => {
                sink.push_span(Span::styled(raw.clone(), current_style.patch(styles.tag())))
            }
            InlineStyleMode::Raw => sink.push_span(Span::raw(raw.clone())),
        },
        Inline::Code(s) => match policy.code {
            InlineStyleMode::Styled => {
                sink.push_span(Span::styled(s.clone(), styles.inline_code()))
            }
            InlineStyleMode::Raw => sink.push_span(Span::raw(s.clone())),
        },
        Inline::SoftBreak => match policy.break_mode {
            InlineBreakMode::TableCell => sink.push_span(Span::raw(" ")),
            InlineBreakMode::Normal { in_metadata_block } => {
                if in_metadata_block {
                    sink.hard_break();
                } else {
                    sink.push_span(Span::raw(" "));
                }
            }
        },
        Inline::HardBreak => match policy.break_mode {
            InlineBreakMode::TableCell => sink.push_span(Span::raw(" ")),
            InlineBreakMode::Normal { .. } => sink.hard_break(),
        },
        Inline::Emphasis(children) => crate::tui::ratatui_md::style::stack::with_patched(
            inline_styles,
            styles.emphasis(),
            |inline_styles| {
                render_inlines(sink, styles, inline_styles, children, policy);
            },
        ),
        Inline::Strong(children) => crate::tui::ratatui_md::style::stack::with_patched(
            inline_styles,
            styles.strong(),
            |inline_styles| {
                render_inlines(sink, styles, inline_styles, children, policy);
            },
        ),
        Inline::Strikethrough(children) => crate::tui::ratatui_md::style::stack::with_patched(
            inline_styles,
            styles.strikethrough(),
            |inline_styles| {
                render_inlines(sink, styles, inline_styles, children, policy);
            },
        ),
        Inline::Subscript(children) => crate::tui::ratatui_md::style::stack::with_patched(
            inline_styles,
            styles.sub_sup(),
            |inline_styles| {
                render_inlines(sink, styles, inline_styles, children, policy);
            },
        ),
        Inline::Superscript(children) => crate::tui::ratatui_md::style::stack::with_patched(
            inline_styles,
            styles.sub_sup(),
            |inline_styles| {
                render_inlines(sink, styles, inline_styles, children, policy);
            },
        ),
        Inline::Link { dest, children } => {
            render_inlines(sink, styles, inline_styles, children, policy);
            if policy.append_url {
                push_formatted_url(sink, styles, dest, policy);
            }
        }
        Inline::Image { dest, alt, .. } => {
            render_inlines(sink, styles, inline_styles, alt, policy);
            if policy.append_url {
                push_formatted_url(sink, styles, dest, policy);
            }
        }
        Inline::FootnoteReference(label) => match policy.footnote_reference {
            InlineStyleMode::Styled => sink.push_span(Span::styled(
                policy.footnote_reference_format.replace("{label}", label),
                styles.footnote_reference(),
            )),
            InlineStyleMode::Raw => sink.push_span(Span::raw(
                policy.footnote_reference_format.replace("{label}", label),
            )),
        },
        Inline::Math(s) => match policy.math {
            InlineStyleMode::Styled => {
                sink.push_span(Span::styled(s.clone(), styles.inline_code()))
            }
            InlineStyleMode::Raw => sink.push_span(Span::raw(s.clone())),
        },
        Inline::Html(s) => match policy.html {
            InlineStyleMode::Styled => sink.render_text_with_style(s, styles.html_inline()),
            InlineStyleMode::Raw => sink.push_span(Span::raw(s.clone())),
        },
    }
}

fn push_formatted_url<'a, S: RenderStyleSheet, Sink: InlineSink<'a>>(
    sink: &mut Sink,
    styles: &S,
    dest: &str,
    policy: InlineRenderPolicy,
) {
    let fmt = policy.link_url_format;
    let Some((prefix, suffix)) = fmt.split_once("{url}") else {
        sink.push_span(" (".into());
        match policy.link_dest {
            InlineStyleMode::Styled => sink.push_span(Span::styled(dest.to_owned(), styles.link())),
            InlineStyleMode::Raw => sink.push_span(Span::raw(dest.to_owned())),
        }
        sink.push_span(")".into());
        return;
    };

    if !prefix.is_empty() {
        sink.push_span(prefix.into());
    }

    match policy.link_dest {
        InlineStyleMode::Styled => sink.push_span(Span::styled(dest.to_owned(), styles.link())),
        InlineStyleMode::Raw => sink.push_span(Span::raw(dest.to_owned())),
    }

    if !suffix.is_empty() {
        sink.push_span(suffix.into());
    }
}

pub(crate) struct TableCellSink<'a, 's> {
    pub spans: &'s mut Vec<Span<'a>>,
}

impl<'a, 's> InlineSink<'a> for TableCellSink<'a, 's> {
    fn push_span(&mut self, span: Span<'a>) {
        self.spans.push(span);
    }

    fn hard_break(&mut self) {
        self.spans.push(Span::raw(" "));
    }

    fn render_text_with_style(&mut self, text: &str, style: Style) {
        self.spans
            .extend(super::table_cell::spans_for_text(text, style));
    }
}
