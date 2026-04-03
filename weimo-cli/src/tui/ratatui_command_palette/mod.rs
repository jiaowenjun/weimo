//! 命令面板状态机与命令描述类型；渲染由宿主（如 weimo-cli `command_dock`）完成。

pub mod state;

pub use state::{Command, PaletteState};
