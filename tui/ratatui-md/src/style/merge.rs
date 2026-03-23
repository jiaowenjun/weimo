use ratatui::style::{Color, Modifier, Style};

#[derive(Clone, Copy, Debug)]
pub(crate) enum ModifierMergeMode {
    Or,
    Replace,
}

pub(crate) fn apply_style_delta(
    mut base: Style,
    fg: Option<Color>,
    bg: Option<Color>,
    add_modifier: Option<Modifier>,
    sub_modifier: Option<Modifier>,
    mode: ModifierMergeMode,
) -> Style {
    if let Some(fg) = fg {
        base.fg = Some(fg);
    }
    if let Some(bg) = bg {
        base.bg = Some(bg);
    }

    match mode {
        ModifierMergeMode::Or => {
            base.add_modifier |= add_modifier.unwrap_or_default();
            base.sub_modifier |= sub_modifier.unwrap_or_default();
            base.add_modifier &= !base.sub_modifier;
        }
        ModifierMergeMode::Replace => {
            if let Some(add_modifier) = add_modifier {
                base.add_modifier = add_modifier;
            }
            if let Some(sub_modifier) = sub_modifier {
                base.sub_modifier = sub_modifier;
            }
        }
    }

    base
}

