mod highlight;
mod key;
mod overlay;
mod source_highlight;
mod textarea;

pub use highlight::{
    find_highlight_matches, HighlightPattern, HighlightPerLine, HighlightQuery, HighlightScope,
};
pub use overlay::{StylePatch, StyledSpan};
pub use source_highlight::{spans_from_text, SourceHighlightHook};
pub use textarea::{CursorBlink, TextView, Textarea, TextareaCache};
