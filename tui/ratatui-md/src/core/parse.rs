use std::ops::Range;

use pulldown_cmark::{Event, Options as ParseOptions, Parser};

pub(crate) type OffsetEvent<'a> = (Event<'a>, Range<usize>);

pub(crate) fn parse_events<'a>(
    input: &'a str,
    parse_options: ParseOptions,
) -> Vec<OffsetEvent<'a>> {
    Parser::new_ext(input, parse_options)
        .into_offset_iter()
        .collect::<Vec<_>>()
}
