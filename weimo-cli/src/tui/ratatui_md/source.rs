use ratatui::style::Style;
use ratatui::text::Line;

#[derive(Debug, Clone)]
pub(crate) struct SourceHighlighter {
    inner: crate::tui::ratatui_md::highlight::parsed::ParsedMarkdownHighlighter<
        crate::tui::ratatui_md::style::sheet::DefaultStyleSheet,
    >,
}

impl SourceHighlighter {
    pub(crate) fn new() -> Self {
        let parse_options = crate::tui::ratatui_md::options::parse_options_from_config(
            crate::tui::ratatui_md::config::config_toml(),
        );
        Self {
            inner: crate::tui::ratatui_md::highlight::parsed::ParsedMarkdownHighlighter::styled(
                crate::tui::ratatui_md::style::sheet::DefaultStyleSheet,
            )
            .with_parse_options(parse_options),
        }
    }

    pub(crate) fn update(&mut self, revision: u64, markdown: &str) {
        self.inner.update(revision, markdown);
    }

    pub(crate) fn highlight_line<'a>(
        &self,
        line: &'a str,
        line_idx: usize,
        base: Style,
    ) -> Line<'a> {
        let spans = self.inner.spans_for_line(line_idx);
        crate::tui::ratatui_md::style::apply::apply_to_str(line, spans, base)
    }
}

impl Default for SourceHighlighter {
    fn default() -> Self {
        Self::new()
    }
}
