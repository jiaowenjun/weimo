use pulldown_cmark::Options as ParseOptions;

use crate::tui::ratatui_md::style::sheet::{DefaultStyleSheet, RenderStyleSheet};

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub(crate) struct LinkOptions {
    pub append_url: bool,
}

impl Default for LinkOptions {
    fn default() -> Self {
        Self { append_url: true }
    }
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub(crate) struct HeadingOptions {
    pub show_prefix: bool,
}

impl Default for HeadingOptions {
    fn default() -> Self {
        Self { show_prefix: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub(crate) enum TaskListMarkerStyle {
    #[default]
    Unicode,
    Ascii,
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub(crate) struct TaskListOptions {
    pub marker_style: TaskListMarkerStyle,
    pub replace_bullet: bool,
}

impl Default for TaskListOptions {
    fn default() -> Self {
        Self {
            marker_style: TaskListMarkerStyle::Unicode,
            replace_bullet: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub(crate) struct RenderOptions {
    pub link: LinkOptions,
    pub heading: HeadingOptions,
    pub task_list: TaskListOptions,
}

#[derive(Debug, Clone)]
#[non_exhaustive]
pub(crate) struct Options<S: RenderStyleSheet = DefaultStyleSheet> {
    pub(crate) styles: S,
    pub parse_options: ParseOptions,
    pub render: RenderOptions,
}

pub(crate) fn default_parse_options() -> ParseOptions {
    let mut parse_options = ParseOptions::empty();
    parse_options.insert(ParseOptions::ENABLE_STRIKETHROUGH);
    parse_options.insert(ParseOptions::ENABLE_TASKLISTS);
    parse_options.insert(ParseOptions::ENABLE_TABLES);
    parse_options.insert(ParseOptions::ENABLE_YAML_STYLE_METADATA_BLOCKS);
    parse_options.insert(ParseOptions::ENABLE_SUPERSCRIPT);
    parse_options.insert(ParseOptions::ENABLE_SUBSCRIPT);
    parse_options.insert(ParseOptions::ENABLE_FOOTNOTES);
    parse_options.insert(ParseOptions::ENABLE_DEFINITION_LIST);
    parse_options.insert(ParseOptions::ENABLE_MATH);

    parse_options
}

pub(crate) fn parse_options_from_config(
    cfg: &crate::tui::ratatui_md::config::toml::ConfigToml,
) -> ParseOptions {
    let mut parse_options = default_parse_options();

    if let Some(disable) = cfg.parse.disable.as_deref() {
        for name in disable {
            if let Some(flag) = parse_flag(name) {
                parse_options.remove(flag);
            }
        }
    }
    if let Some(enable) = cfg.parse.enable.as_deref() {
        for name in enable {
            if let Some(flag) = parse_flag(name) {
                parse_options.insert(flag);
            }
        }
    }

    parse_options
}

pub(crate) fn render_options_from_config(
    cfg: &crate::tui::ratatui_md::config::toml::ConfigToml,
) -> RenderOptions {
    let mut render = RenderOptions::default();

    if let Some(link) = cfg.render.link.as_ref()
        && let Some(append_url) = link.append_url
    {
        render.link.append_url = append_url;
    }
    if let Some(heading) = cfg.render.heading.as_ref()
        && let Some(show_prefix) = heading.show_prefix
    {
        render.heading.show_prefix = show_prefix;
    }
    if let Some(task_list) = cfg.render.task_list.as_ref() {
        if let Some(replace_bullet) = task_list.replace_bullet {
            render.task_list.replace_bullet = replace_bullet;
        }
        if let Some(style) = task_list.marker_style.as_deref() {
            render.task_list.marker_style = match style.trim().to_ascii_lowercase().as_str() {
                "unicode" => TaskListMarkerStyle::Unicode,
                "ascii" => TaskListMarkerStyle::Ascii,
                _ => render.task_list.marker_style,
            };
        }
    }

    render
}

impl<S: RenderStyleSheet> Options<S> {
    pub fn new(styles: S) -> Self {
        Self {
            styles,
            parse_options: default_parse_options(),
            render: RenderOptions::default(),
        }
    }
}

fn parse_flag(name: &str) -> Option<ParseOptions> {
    let normalized = name.trim().to_ascii_lowercase().replace('-', "_");
    match normalized.as_str() {
        "strikethrough" => Some(ParseOptions::ENABLE_STRIKETHROUGH),
        "tasklists" | "task_list" => Some(ParseOptions::ENABLE_TASKLISTS),
        "tables" => Some(ParseOptions::ENABLE_TABLES),
        "yaml_metadata" | "yaml_style_metadata_blocks" => {
            Some(ParseOptions::ENABLE_YAML_STYLE_METADATA_BLOCKS)
        }
        "superscript" => Some(ParseOptions::ENABLE_SUPERSCRIPT),
        "subscript" => Some(ParseOptions::ENABLE_SUBSCRIPT),
        "footnotes" => Some(ParseOptions::ENABLE_FOOTNOTES),
        "definition_list" | "definition_lists" => Some(ParseOptions::ENABLE_DEFINITION_LIST),
        "math" => Some(ParseOptions::ENABLE_MATH),
        _ => None,
    }
}

impl Default for Options<DefaultStyleSheet> {
    fn default() -> Self {
        Self::new(DefaultStyleSheet)
    }
}
