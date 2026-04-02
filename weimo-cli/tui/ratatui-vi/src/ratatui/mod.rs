mod highlight;
mod key;
mod overlay;
mod source_highlight;
mod textarea;

pub use highlight::{
    HighlightPattern, HighlightPerLine, HighlightQuery, HighlightScope, find_highlight_matches,
};
pub use overlay::{StylePatch, StyledSpan};
pub use source_highlight::{SourceHighlightHook, spans_from_text};
pub use textarea::{CursorBlink, TextView, Textarea, TextareaCache};
