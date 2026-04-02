//! 命令面板组件（`CommandPalette` 尚未接入 weimo-cli 主流程时会产生 dead_code，属预期）。

#![allow(dead_code)]

pub mod layout;
pub mod state;
pub mod widget;

pub use state::{Command, PaletteState};
