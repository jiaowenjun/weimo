#![allow(dead_code, unused_imports)]

mod command;
mod config;
mod core;
mod motion;
mod operator;
mod parser;
mod range;
#[cfg(feature = "tui")]
mod ratatui;
mod register;
mod search;
mod selection;
mod substitute;
mod text_object;
mod util;
mod vi;

pub use command::{CmdlineAction, CmdlineKind, Command, InsertStart};
pub use config::{Config, EditorConfig, EditorShortcuts, KeyChord, KeyChordByPlatform, TuiConfig};
pub use core::{EditInput, TextBuffer};
pub use motion::{FindDir, Motion, MotionFlags, WordKind};
pub use operator::Operator;
pub use range::RangeSpec;
#[cfg(feature = "tui")]
pub use ratatui::{CursorBlink, TextView, Textarea, TextareaCache};
#[cfg(feature = "tui")]
pub use ratatui::{HighlightPattern, HighlightPerLine, HighlightQuery, HighlightScope};
#[cfg(feature = "tui")]
pub use ratatui::{SourceHighlightHook, spans_from_text};
#[cfg(feature = "tui")]
pub use ratatui::{StylePatch, StyledSpan};
pub use register::{RegisterId, RegisterKind};
pub use search::{SearchDir, SearchState, search, search_next};
pub use selection::{Count, CursorPos, Selection, compute_selection};
pub use text_object::{TextObject, compute_text_object_selection};
pub use vi::{Modifiers, ViEditor, ViEffect, ViKey, ViKeyCode, ViMode};
