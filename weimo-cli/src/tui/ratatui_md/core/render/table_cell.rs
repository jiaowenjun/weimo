use itertools::{Itertools, Position};
use ratatui::style::Style;
use ratatui::text::Span;

pub(crate) fn spans_for_text<'a>(text: &str, style: Style) -> Vec<Span<'a>> {
    let mut out = Vec::new();
    for (position, part) in text.lines().with_position() {
        if !matches!(position, Position::First) {
            out.push(Span::raw(" "));
        }
        out.push(Span::styled(part.to_owned(), style));
    }
    out
}
