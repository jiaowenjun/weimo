use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::tui::ratatui_md::style::patch::StyledSpan;

fn clipped_bounds(line_len: usize, spans: &[StyledSpan]) -> Vec<usize> {
    let mut bounds = Vec::with_capacity(spans.len() * 2 + 2);
    bounds.push(0);
    bounds.push(line_len);
    for s in spans {
        bounds.push(s.start_byte.min(line_len));
        bounds.push(s.end_byte.min(line_len));
    }
    bounds.sort_unstable();
    bounds.dedup();
    bounds
}

fn patches_covering(spans: &[StyledSpan], start: usize, end: usize) -> Vec<(usize, &StyledSpan)> {
    let mut covering = spans
        .iter()
        .enumerate()
        .filter(|(_, s)| s.start_byte <= start && s.end_byte >= end)
        .collect::<Vec<_>>();

    covering.sort_by(|(i_a, a), (i_b, b)| {
        let len_a = a.end_byte.saturating_sub(a.start_byte);
        let len_b = b.end_byte.saturating_sub(b.start_byte);
        len_b.cmp(&len_a).then_with(|| i_a.cmp(i_b))
    });

    covering
}

fn apply_to_plain(
    plain: &str,
    bounds: &[usize],
    spans: &[StyledSpan],
    mut base_style_at: impl FnMut(usize) -> Style,
) -> Vec<Span<'static>> {
    let mut out = Vec::with_capacity(bounds.len().saturating_sub(1));

    for w in bounds.windows(2) {
        let start = w[0];
        let end = w[1];
        if start >= end {
            continue;
        }
        let Some(seg_text) = plain.get(start..end) else {
            continue;
        };
        if seg_text.is_empty() {
            continue;
        }

        let mut style = base_style_at(start);
        for (_, s) in patches_covering(spans, start, end) {
            style = s.patch.apply(style);
        }

        out.push(Span::styled(seg_text.to_owned(), style));
    }

    out
}

pub(crate) fn apply_to_str<'a>(line: &'a str, spans: &[StyledSpan], base: Style) -> Line<'a> {
    if spans.is_empty() {
        return Line::styled(line, base);
    }

    let bounds = clipped_bounds(line.len(), spans);
    let owned_spans = apply_to_plain(line, &bounds, spans, |_| base);
    Line::from(owned_spans)
}

pub(crate) fn apply_to_owned_str(line: &str, spans: &[StyledSpan], base: Style) -> Line<'static> {
    let borrowed = apply_to_str(line, spans, base);
    Line::from(
        borrowed
            .spans
            .iter()
            .map(|s| Span::styled(s.content.to_string(), s.style))
            .collect::<Vec<_>>(),
    )
}
