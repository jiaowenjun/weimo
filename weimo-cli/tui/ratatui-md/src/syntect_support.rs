#[cfg(feature = "fenced-code-highlight")]
use std::collections::BTreeMap;
#[cfg(feature = "fenced-code-highlight")]
use std::sync::LazyLock;
#[cfg(feature = "fenced-code-highlight")]
use syntect::{
    easy::HighlightLines,
    highlighting::{Theme, ThemeSet},
    parsing::{SyntaxReference, SyntaxSet},
};

#[cfg(feature = "fenced-code-highlight")]
struct SyntectSupport {
    syntax_set: SyntaxSet,
    theme: Theme,
}

#[cfg(feature = "fenced-code-highlight")]
static SYNTECT_SUPPORT: LazyLock<SyntectSupport> = LazyLock::new(|| {
    let cfg = crate::tui::ratatui_md::config::config_toml();
    let syntax_set = SyntaxSet::load_defaults_newlines();
    let theme_set = ThemeSet::load_defaults();

    let mut candidates: Vec<&str> = Vec::new();
    if let Some(primary) = cfg.fenced_code_highlight.theme.as_deref() {
        candidates.push(primary);
    } else {
        candidates.push("base16-ocean.dark");
    }
    if let Some(fallbacks) = cfg.fenced_code_highlight.theme_fallback.as_deref() {
        candidates.extend(fallbacks.iter().map(|s| s.as_str()));
    } else {
        candidates.push("InspiredGitHub");
    }

    let theme = candidates
        .into_iter()
        .find_map(|name| theme_set.themes.get(name))
        .or_else(|| theme_set.themes.values().next())
        .cloned()
        .unwrap_or_default();
    SyntectSupport { syntax_set, theme }
});

#[cfg(feature = "fenced-code-highlight")]
static LANGUAGE_ALIAS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    let cfg = crate::tui::ratatui_md::config::config_toml();
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    map.insert("rs".to_owned(), "rust".to_owned());
    map.insert("py".to_owned(), "python".to_owned());
    map.insert("js".to_owned(), "javascript".to_owned());
    map.insert("ts".to_owned(), "typescript".to_owned());
    map.insert("sh".to_owned(), "bash".to_owned());
    map.insert("zsh".to_owned(), "bash".to_owned());
    map.insert("yml".to_owned(), "yaml".to_owned());
    map.insert("c++".to_owned(), "cpp".to_owned());

    if let Some(overrides) = cfg.fenced_code_highlight.language_alias.as_ref() {
        for (k, v) in overrides {
            map.insert(k.to_owned(), v.to_owned());
        }
    }

    map
});

#[cfg(feature = "fenced-code-highlight")]
pub(crate) fn syntax_set() -> &'static SyntaxSet {
    &SYNTECT_SUPPORT.syntax_set
}

#[cfg(feature = "fenced-code-highlight")]
pub(crate) fn theme() -> &'static Theme {
    &SYNTECT_SUPPORT.theme
}

#[cfg(feature = "fenced-code-highlight")]
pub(crate) fn syntax_for_token(token: &str) -> Option<&'static SyntaxReference> {
    let normalized = token.trim().to_ascii_lowercase();
    let token = LANGUAGE_ALIAS
        .get(normalized.as_str())
        .map(|v| v.as_str())
        .unwrap_or(token.trim());
    syntax_set().find_syntax_by_token(token)
}

#[cfg(feature = "fenced-code-highlight")]
pub(crate) fn highlighter_for_token(token: &str) -> Option<HighlightLines<'static>> {
    let syntax = syntax_for_token(token)?;
    Some(HighlightLines::new(syntax, theme()))
}
