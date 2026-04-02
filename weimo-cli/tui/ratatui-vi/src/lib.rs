//! Vi 编辑内核与 ratatui 适配。含大量可组合 API，当前 weimo-cli 仅使用其子集。

#![allow(dead_code)]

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

// weimo-cli 通过 crate 根导入的类型（其余请用 `ratatui_vi::子模块`）。
#[cfg(all(feature = "tui", test))]
pub use ratatui::StylePatch;
#[cfg(feature = "tui")]
pub use ratatui::{
    CursorBlink, HighlightQuery, SourceHighlightHook, StyledSpan, TextView, Textarea, TextareaCache,
};
pub use selection::Selection;
pub use vi::{ViEditor, ViEffect, ViMode};
