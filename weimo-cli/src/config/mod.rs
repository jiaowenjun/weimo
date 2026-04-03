mod app;
mod keymap;
mod load;
mod migration;
mod paths;
mod ui;

#[cfg(test)]
mod tests;

pub use self::app::*;
pub use self::keymap::*;
pub use self::load::{load_or_init_config, resolved_base_url};
pub use self::ui::*;

pub(super) const DEFAULT_CONFIG_TOML: &str = include_str!("../../config.toml");
pub(super) const APP_DIR_NAME: &str = "weimo-cli";
pub(super) const LEGACY_MEMO_OPEN_PREVIEW_BINDING: &str =
    r#"open_preview = { default = ["Space", "Enter"] }"#;
pub(super) const MEMO_OPEN_PREVIEW_BINDING: &str = r#"open_preview = { default = ["Space"] }"#;
