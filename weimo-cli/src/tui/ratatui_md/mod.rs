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
    crate::tui::ratatui_md::markdown_format::format_markdown(input)
}

pub fn render_source(input: &str) -> Text<'_> {
    let mut hl = crate::tui::ratatui_md::source::SourceHighlighter::new();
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

pub(crate) fn render_inner<'a, S>(
    input: &'a str,
    options: &crate::tui::ratatui_md::options::Options<S>,
) -> Text<'a>
where
    S: crate::tui::ratatui_md::style::sheet::RenderStyleSheet,
{
    let parsed =
        crate::tui::ratatui_md::core::parsed::ParsedMarkdown::new(input, options.parse_options);
    let document = crate::tui::ratatui_md::core::ir::build_document_from_events(
        parsed.events(),
        parsed.input(),
        &options.styles,
    );
    crate::tui::ratatui_md::core::render::render_document(&document, options)
}

fn default_render_options()
-> crate::tui::ratatui_md::options::Options<crate::tui::ratatui_md::style::sheet::DefaultStyleSheet>
{
    let cfg = crate::tui::ratatui_md::config::config_toml();
    crate::tui::ratatui_md::options::Options {
        styles: crate::tui::ratatui_md::style::sheet::DefaultStyleSheet,
        parse_options: crate::tui::ratatui_md::options::parse_options_from_config(cfg),
        render: crate::tui::ratatui_md::options::render_options_from_config(cfg),
    }
}
