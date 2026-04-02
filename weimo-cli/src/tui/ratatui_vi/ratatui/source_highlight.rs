use ratatui::text::Text;

use super::{StylePatch, StyledSpan};

pub fn spans_from_text(text: &Text<'_>, expected_lines: usize) -> Vec<Vec<StyledSpan>> {
    let mut per_line_spans: Vec<Vec<StyledSpan>> = vec![Vec::new(); expected_lines];
    let n = expected_lines.min(text.lines.len());

    for (i, line) in text.lines.iter().enumerate().take(n) {
        let mut byte_off: usize = 0;
        for span in line.spans.iter() {
            let s = span.content.as_ref();
            if s.is_empty() {
                continue;
            }
            let patch = StylePatch::from(span.style);
            let start_byte = byte_off;
            let end_byte = byte_off.saturating_add(s.len());
            if patch != StylePatch::default() {
                per_line_spans[i].push(StyledSpan {
                    start_byte,
                    end_byte,
                    patch,
                });
            }
            byte_off = end_byte;
        }
    }

    per_line_spans
}

pub struct SourceHighlightHook<F> {
    render: F,
    cached_revision: u64,
    per_line_spans: Vec<Vec<StyledSpan>>,
}

impl<F> SourceHighlightHook<F>
where
    F: for<'a> Fn(&'a str) -> Text<'a>,
{
    pub fn new(render: F) -> Self {
        Self {
            render,
            cached_revision: u64::MAX,
            per_line_spans: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        self.cached_revision = u64::MAX;
        self.per_line_spans.clear();
    }

    pub fn needs_update(&self, revision: u64, expected_lines: usize) -> bool {
        self.cached_revision != revision || self.per_line_spans.len() != expected_lines
    }

    pub fn update(&mut self, revision: u64, source: &str, expected_lines: usize) {
        if self.cached_revision == revision && self.per_line_spans.len() == expected_lines {
            return;
        }

        let highlighted = (self.render)(source);
        self.per_line_spans = spans_from_text(&highlighted, expected_lines);
        self.cached_revision = revision;
    }

    pub fn update_with(
        &mut self,
        revision: u64,
        expected_lines: usize,
        source: impl FnOnce() -> String,
    ) {
        if !self.needs_update(revision, expected_lines) {
            return;
        }
        let source = source();
        self.update(revision, source.as_str(), expected_lines);
    }

    pub fn append_line_spans(&self, out: &mut Vec<StyledSpan>, line_idx: usize) {
        if let Some(spans) = self.per_line_spans.get(line_idx) {
            out.extend(spans.iter().copied());
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{
        style::{Color, Style},
        text::{Line, Span, Text},
    };

    use super::{SourceHighlightHook, spans_from_text};
    use crate::tui::ratatui_vi::ratatui::{StylePatch, StyledSpan};

    #[test]
    fn spans_from_text_tracks_utf8_byte_offsets_and_filters_default_style() {
        let text = Text::from(vec![
            Line::from(vec![
                Span::raw("a"),
                Span::styled("好", Style::default().fg(Color::Red)),
                Span::styled("b", Style::default()),
            ]),
            Line::from(vec![Span::styled("x", Style::default().bg(Color::Blue))]),
        ]);

        let spans = spans_from_text(&text, 2);
        assert_eq!(spans.len(), 2);

        assert_eq!(
            spans[0],
            vec![StyledSpan {
                start_byte: 1,
                end_byte: 1 + "好".len(),
                patch: StylePatch {
                    fg: Some(Color::Red),
                    ..StylePatch::default()
                },
            }]
        );

        assert_eq!(
            spans[1],
            vec![StyledSpan {
                start_byte: 0,
                end_byte: 1,
                patch: StylePatch {
                    bg: Some(Color::Blue),
                    ..StylePatch::default()
                },
            }]
        );
    }

    #[test]
    fn update_with_skips_source_allocation_when_revision_is_fresh() {
        let mut hook = SourceHighlightHook::new(|src: &str| Text::raw(src));

        let mut calls = 0usize;
        hook.update_with(1, 1, || {
            calls += 1;
            "abc".to_string()
        });
        assert_eq!(calls, 1);

        hook.update_with(1, 1, || {
            calls += 1;
            "def".to_string()
        });
        assert_eq!(calls, 1);
    }
}
