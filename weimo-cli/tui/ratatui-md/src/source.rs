use ratatui::style::Style;
use ratatui::text::Line;

#[derive(Debug, Clone)]
pub(crate) struct SourceHighlighter {
    inner:
        crate::highlight::parsed::ParsedMarkdownHighlighter<crate::style::sheet::DefaultStyleSheet>,
}

impl SourceHighlighter {
    pub(crate) fn new() -> Self {
        let parse_options = crate::options::parse_options_from_config(crate::config::config_toml());
        Self {
            inner: crate::highlight::parsed::ParsedMarkdownHighlighter::styled(
                crate::style::sheet::DefaultStyleSheet,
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
        crate::style::apply::apply_to_str(line, spans, base)
    }
}

impl Default for SourceHighlighter {
    fn default() -> Self {
        Self::new()
    }
}
