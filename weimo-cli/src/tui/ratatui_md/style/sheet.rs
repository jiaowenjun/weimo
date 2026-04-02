use ratatui::style::Style;
use std::sync::OnceLock;

use crate::tui::ratatui_md::config::config_toml;
use crate::tui::ratatui_md::style::patch::StylePatch;

pub(crate) trait RenderStyleSheet: Clone + Send + Sync + 'static {
    fn heading(&self, level: u8) -> Style;
    fn code(&self) -> Style;
    fn inline_code(&self) -> Style {
        self.code()
    }
    fn code_block(&self) -> Style {
        DefaultStyleSheet.code_block()
    }
    fn code_fence(&self) -> Style {
        DefaultStyleSheet.code_fence()
    }
    fn link(&self) -> Style;
    fn tag(&self) -> Style {
        self.link()
    }
    fn blockquote(&self) -> Style;
    fn metadata_block(&self) -> Style;
    fn list_marker(&self) -> Style {
        DefaultStyleSheet.list_marker()
    }

    fn emphasis(&self) -> Style {
        DefaultStyleSheet.emphasis()
    }

    fn strong(&self) -> Style {
        DefaultStyleSheet.strong()
    }

    fn strikethrough(&self) -> Style {
        DefaultStyleSheet.strikethrough()
    }

    fn sub_sup(&self) -> Style {
        DefaultStyleSheet.sub_sup()
    }

    fn definition_list_term(&self) -> Style {
        DefaultStyleSheet.definition_list_term()
    }

    fn footnote_reference(&self) -> Style {
        DefaultStyleSheet.footnote_reference()
    }

    fn footnote_label(&self) -> Style {
        DefaultStyleSheet.footnote_label()
    }

    fn html_inline(&self) -> Style {
        DefaultStyleSheet.html_inline()
    }

    fn html_block(&self) -> Style {
        DefaultStyleSheet.html_block()
    }

    fn task_list_marker(&self, _checked: bool) -> Style {
        self.list_marker()
    }
}

pub(crate) trait SourceStyleSheet: RenderStyleSheet {
    fn source_heading(&self, level: u8) -> StylePatch {
        StylePatch::from(self.heading(level))
    }

    fn source_code_fence(&self) -> StylePatch {
        StylePatch::from(self.code_fence())
    }

    fn source_code_block(&self) -> StylePatch {
        StylePatch::from(self.code_block())
    }

    fn source_inline_code(&self) -> StylePatch {
        StylePatch::from(self.inline_code())
    }

    fn source_link(&self) -> StylePatch {
        StylePatch::from(self.link())
    }

    fn source_tag(&self) -> StylePatch {
        StylePatch::from(self.tag())
    }

    fn source_blockquote(&self) -> StylePatch {
        StylePatch::from(self.blockquote())
    }

    fn source_metadata_block(&self) -> StylePatch {
        StylePatch::from(self.metadata_block())
    }

    fn source_list_marker(&self) -> StylePatch {
        StylePatch::from(self.list_marker())
    }

    fn source_task_list_marker(&self, checked: bool) -> StylePatch {
        StylePatch::from(self.task_list_marker(checked))
    }

    fn source_emphasis(&self) -> StylePatch {
        StylePatch::from(self.emphasis())
    }

    fn source_strong(&self) -> StylePatch {
        StylePatch::from(self.strong())
    }

    fn source_strikethrough(&self) -> StylePatch {
        StylePatch::from(self.strikethrough())
    }

    fn source_sub_sup(&self) -> StylePatch {
        StylePatch::from(self.sub_sup())
    }

    fn source_definition_list_term(&self) -> StylePatch {
        StylePatch::from(self.definition_list_term())
    }

    fn source_footnote_reference(&self) -> StylePatch {
        StylePatch::from(self.footnote_reference())
    }

    fn source_footnote_label(&self) -> StylePatch {
        StylePatch::from(self.footnote_label())
    }

    fn source_html_inline(&self) -> StylePatch {
        StylePatch::from(self.html_inline())
    }

    fn source_html_block(&self) -> StylePatch {
        StylePatch::from(self.html_block())
    }

    fn source_math(&self) -> StylePatch {
        StylePatch::from(self.inline_code())
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DefaultStyleSheet;

static DEFAULT_STYLE_SHEET_CONFIG: OnceLock<ResolvedStyleSheetConfig> = OnceLock::new();

impl RenderStyleSheet for DefaultStyleSheet {
    fn heading(&self, level: u8) -> Style {
        default_style_sheet_config().heading(level)
    }

    fn code(&self) -> Style {
        default_style_sheet_config().inline_code
    }

    fn inline_code(&self) -> Style {
        default_style_sheet_config().inline_code
    }

    fn code_block(&self) -> Style {
        default_style_sheet_config().code_block
    }

    fn code_fence(&self) -> Style {
        default_style_sheet_config().code_fence
    }

    fn link(&self) -> Style {
        default_style_sheet_config().link
    }

    fn tag(&self) -> Style {
        default_style_sheet_config().tag
    }

    fn blockquote(&self) -> Style {
        default_style_sheet_config().blockquote
    }

    fn metadata_block(&self) -> Style {
        default_style_sheet_config().metadata_block
    }

    fn list_marker(&self) -> Style {
        default_style_sheet_config().list_marker
    }

    fn emphasis(&self) -> Style {
        default_style_sheet_config().emphasis
    }

    fn strong(&self) -> Style {
        default_style_sheet_config().strong
    }

    fn strikethrough(&self) -> Style {
        default_style_sheet_config().strikethrough
    }

    fn sub_sup(&self) -> Style {
        default_style_sheet_config().sub_sup
    }

    fn definition_list_term(&self) -> Style {
        default_style_sheet_config().definition_list_term
    }

    fn footnote_reference(&self) -> Style {
        default_style_sheet_config().footnote_reference
    }

    fn footnote_label(&self) -> Style {
        default_style_sheet_config().footnote_label
    }

    fn html_inline(&self) -> Style {
        default_style_sheet_config().html_inline
    }

    fn html_block(&self) -> Style {
        default_style_sheet_config().html_block
    }
}

impl SourceStyleSheet for DefaultStyleSheet {}

fn default_style_sheet_config() -> &'static ResolvedStyleSheetConfig {
    DEFAULT_STYLE_SHEET_CONFIG.get_or_init(ResolvedStyleSheetConfig::load_default)
}

#[derive(Clone, Copy, Debug)]
struct ResolvedStyleSheetConfig {
    heading_1: Style,
    heading_2: Style,
    heading_3: Style,
    heading_4: Style,
    heading_5: Style,
    heading_other: Style,
    inline_code: Style,
    code_block: Style,
    code_fence: Style,
    link: Style,
    tag: Style,
    blockquote: Style,
    metadata_block: Style,
    list_marker: Style,
    emphasis: Style,
    strong: Style,
    strikethrough: Style,
    sub_sup: Style,
    definition_list_term: Style,
    footnote_reference: Style,
    footnote_label: Style,
    html_inline: Style,
    html_block: Style,
}

impl ResolvedStyleSheetConfig {
    fn load_default() -> Self {
        Self::from_config(config_toml())
    }

    fn from_config(cfg: &crate::tui::ratatui_md::config::toml::ConfigToml) -> Self {
        fn resolve(
            map: &std::collections::BTreeMap<
                String,
                crate::tui::ratatui_md::style::config::StyleOverride,
            >,
            key: &str,
        ) -> Style {
            map.get(key)
                .cloned()
                .unwrap_or_default()
                .apply_to(Style::new())
        }

        let style = &cfg.style;

        Self {
            heading_1: resolve(style, "heading_1"),
            heading_2: resolve(style, "heading_2"),
            heading_3: resolve(style, "heading_3"),
            heading_4: resolve(style, "heading_4"),
            heading_5: resolve(style, "heading_5"),
            heading_other: resolve(style, "heading_other"),
            inline_code: resolve(style, "inline_code"),
            code_block: resolve(style, "code_block"),
            code_fence: resolve(style, "code_fence"),
            link: resolve(style, "link"),
            tag: resolve(style, "tag"),
            blockquote: resolve(style, "blockquote"),
            metadata_block: resolve(style, "metadata_block"),
            list_marker: resolve(style, "list_marker"),
            emphasis: resolve(style, "emphasis"),
            strong: resolve(style, "strong"),
            strikethrough: resolve(style, "strikethrough"),
            sub_sup: resolve(style, "sub_sup"),
            definition_list_term: resolve(style, "definition_list_term"),
            footnote_reference: resolve(style, "footnote_reference"),
            footnote_label: resolve(style, "footnote_label"),
            html_inline: resolve(style, "html_inline"),
            html_block: resolve(style, "html_block"),
        }
    }

    fn heading(&self, level: u8) -> Style {
        match level {
            1 => self.heading_1,
            2 => self.heading_2,
            3 => self.heading_3,
            4 => self.heading_4,
            5 => self.heading_5,
            _ => self.heading_other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolved_style_sheet_config_is_built_from_config_toml_style() {
        let cfg: crate::tui::ratatui_md::config::toml::ConfigToml =
            toml::from_str(include_str!("../config.toml")).unwrap();

        let resolved = ResolvedStyleSheetConfig::from_config(&cfg);
        assert_eq!(
            resolved.code_fence,
            cfg.style
                .get("code_fence")
                .cloned()
                .unwrap_or_default()
                .apply_to(Style::new())
        );
    }

    #[test]
    fn render_style_sheet_trait_defaults_match_config() {
        #[derive(Clone)]
        struct Dummy;

        impl RenderStyleSheet for Dummy {
            fn heading(&self, _level: u8) -> Style {
                Style::new()
            }

            fn code(&self) -> Style {
                Style::new()
            }

            fn link(&self) -> Style {
                Style::new()
            }

            fn blockquote(&self) -> Style {
                Style::new()
            }

            fn metadata_block(&self) -> Style {
                Style::new()
            }
        }

        let dummy = Dummy;
        assert_eq!(dummy.code_fence(), DefaultStyleSheet.code_fence());
    }
}
