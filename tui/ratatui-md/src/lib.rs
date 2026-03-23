//! A simple markdown renderer for Ratatui.
//!
//! This module converts Markdown to a `ratatui::text::Text` value. It uses `pulldown-cmark` to
//! parse Markdown and maps the events into styled `Text`.

use ratatui::style::Style;
use ratatui::text::Text;

pub fn render(input: &str) -> Text<'_> {
    render_inner(input, &default_render_options())
}

pub fn format(input: &str) -> String {
    crate::markdown_format::format_markdown(input)
}

pub fn render_source(input: &str) -> Text<'_> {
    let mut hl = crate::source::SourceHighlighter::new();
    hl.update(1, input);

    Text::from(
        input
            .lines()
            .enumerate()
            .map(|(i, line)| hl.highlight_line(line, i, Style::default()))
            .collect::<Vec<_>>(),
    )
}

mod config;
mod core;
mod highlight;
mod markdown_format;
mod options;
mod source;
mod style;
#[cfg(feature = "fenced-code-highlight")]
mod syntect_support;

pub(crate) fn render_inner<'a, S>(input: &'a str, options: &crate::options::Options<S>) -> Text<'a>
where
    S: crate::style::sheet::RenderStyleSheet,
{
    let parsed = crate::core::parsed::ParsedMarkdown::new(input, options.parse_options);
    let document = crate::core::ir::build_document_from_events(
        parsed.events(),
        parsed.input(),
        &options.styles,
    );
    crate::core::render::render_document(&document, options)
}

fn default_render_options() -> crate::options::Options<crate::style::sheet::DefaultStyleSheet> {
    let cfg = crate::config::config_toml();
    crate::options::Options {
        styles: crate::style::sheet::DefaultStyleSheet,
        parse_options: crate::options::parse_options_from_config(cfg),
        render: crate::options::render_options_from_config(cfg),
    }
}
