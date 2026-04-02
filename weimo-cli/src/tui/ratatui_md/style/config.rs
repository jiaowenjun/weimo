use ratatui::style::{Color, Modifier, Style};
use serde::Deserialize;

use crate::tui::ratatui_md::style::merge::{ModifierMergeMode, apply_style_delta};

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct StyleOverride {
    pub fg: Option<String>,
    pub bg: Option<String>,
    pub modifiers: Option<Vec<String>>,
    pub remove_modifiers: Option<Vec<String>>,
}

impl StyleOverride {
    pub fn apply_to(self, base: Style) -> Style {
        let fg = self.fg.as_deref().and_then(parse_color);
        let bg = self.bg.as_deref().and_then(parse_color);

        let mut add_modifier = None;
        let mut sub_modifier = None;

        if let Some(items) = self.modifiers {
            let modifier = items
                .into_iter()
                .filter_map(|m| parse_modifier(&m))
                .fold(Modifier::empty(), |acc, m| acc | m);
            add_modifier = Some(modifier);
            sub_modifier = Some(Modifier::empty());
        }

        if let Some(items) = self.remove_modifiers {
            let modifier = items
                .into_iter()
                .filter_map(|m| parse_modifier(&m))
                .fold(Modifier::empty(), |acc, m| acc | m);
            sub_modifier = Some(modifier);
        }

        apply_style_delta(
            base,
            fg,
            bg,
            add_modifier,
            sub_modifier,
            ModifierMergeMode::Replace,
        )
    }
}

fn parse_color(raw: &str) -> Option<Color> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#')
        && hex.len() == 6
    {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        return Some(Color::Rgb(r, g, b));
    }

    let s = s.to_ascii_lowercase();
    match s.as_str() {
        "reset" => Some(Color::Reset),
        "black" => Some(Color::Black),
        "red" => Some(Color::Red),
        "green" => Some(Color::Green),
        "yellow" => Some(Color::Yellow),
        "blue" => Some(Color::Blue),
        "magenta" => Some(Color::Magenta),
        "cyan" => Some(Color::Cyan),
        "gray" | "grey" => Some(Color::Gray),
        "dark_gray" | "dark_grey" => Some(Color::DarkGray),
        "light_red" => Some(Color::LightRed),
        "light_green" => Some(Color::LightGreen),
        "light_yellow" => Some(Color::LightYellow),
        "light_blue" => Some(Color::LightBlue),
        "light_magenta" => Some(Color::LightMagenta),
        "light_cyan" => Some(Color::LightCyan),
        "white" => Some(Color::White),
        _ => parse_color_extended(&s),
    }
}

fn parse_color_extended(s: &str) -> Option<Color> {
    if let Some(rest) = s.strip_prefix("indexed(").and_then(|v| v.strip_suffix(')')) {
        let idx: u8 = rest.trim().parse().ok()?;
        return Some(Color::Indexed(idx));
    }

    if let Some(rest) = s.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) {
        let mut parts = rest.split(',').map(|p| p.trim());
        let r: u8 = parts.next()?.parse().ok()?;
        let g: u8 = parts.next()?.parse().ok()?;
        let b: u8 = parts.next()?.parse().ok()?;
        return Some(Color::Rgb(r, g, b));
    }

    None
}

fn parse_modifier(raw: &str) -> Option<Modifier> {
    let s = raw.trim().to_ascii_lowercase();
    match s.as_str() {
        "bold" => Some(Modifier::BOLD),
        "dim" => Some(Modifier::DIM),
        "italic" => Some(Modifier::ITALIC),
        "underlined" | "underline" => Some(Modifier::UNDERLINED),
        "slow_blink" => Some(Modifier::SLOW_BLINK),
        "rapid_blink" => Some(Modifier::RAPID_BLINK),
        "reversed" | "reverse" => Some(Modifier::REVERSED),
        "hidden" => Some(Modifier::HIDDEN),
        "crossed_out" | "crossedout" | "strike" | "strikethrough" => Some(Modifier::CROSSED_OUT),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_override_modifiers_replace_base() {
        let base = Style::new().bold().italic();
        let out = StyleOverride {
            modifiers: Some(vec![]),
            ..StyleOverride::default()
        }
        .apply_to(base);
        assert_eq!(out.add_modifier, Modifier::empty());
        assert_eq!(out.sub_modifier, Modifier::empty());
    }
}
