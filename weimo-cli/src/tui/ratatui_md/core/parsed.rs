use std::ops::Range;

use pulldown_cmark::{Event, Options as ParseOptions};

#[derive(Debug, Clone)]
pub struct ParsedMarkdown<'a> {
    input: &'a str,
    events: Vec<(Event<'a>, Range<usize>)>,
}

impl<'a> ParsedMarkdown<'a> {
    pub fn new(input: &'a str, parse_options: ParseOptions) -> Self {
        let events = crate::tui::ratatui_md::core::parse::parse_events(input, parse_options);
        Self { input, events }
    }

    pub fn input(&self) -> &'a str {
        self.input
    }

    pub fn events(&self) -> &[(Event<'a>, Range<usize>)] {
        &self.events
    }
}
