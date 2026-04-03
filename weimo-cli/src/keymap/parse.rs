use anyhow::{Result, anyhow};
use crossterm::event::{KeyCode, KeyModifiers};

pub(super) fn is_modifier_token(s: &str) -> bool {
    matches!(
        s.to_ascii_lowercase().as_str(),
        "ctrl" | "control" | "alt" | "shift" | "super" | "hyper" | "meta" | "cmd" | "command"
    )
}

pub(super) fn modifier_from_token(s: &str) -> Result<KeyModifiers> {
    let s = s.trim().to_ascii_lowercase();
    match s.as_str() {
        "ctrl" | "control" => Ok(KeyModifiers::CONTROL),
        "alt" => Ok(KeyModifiers::ALT),
        "shift" => Ok(KeyModifiers::SHIFT),
        "super" | "cmd" | "command" => Ok(KeyModifiers::SUPER),
        "hyper" => Ok(KeyModifiers::HYPER),
        "meta" => Ok(KeyModifiers::META),
        _ => Err(anyhow!("未知修饰键: {}", s)),
    }
}

pub(super) fn parse_key_code(raw: &str, modifiers: KeyModifiers) -> Result<KeyCode> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(anyhow!("主键不能为空"));
    }

    let lower = s.to_ascii_lowercase();
    let code = match lower.as_str() {
        "esc" | "escape" => KeyCode::Esc,
        "enter" | "return" => KeyCode::Enter,
        "tab" => KeyCode::Tab,
        "backtab" => KeyCode::BackTab,
        "backspace" => KeyCode::Backspace,
        "space" => KeyCode::Char(' '),
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "pageup" | "pgup" => KeyCode::PageUp,
        "pagedown" | "pgdn" => KeyCode::PageDown,
        _ if lower.starts_with('f') && lower.len() > 1 => {
            let n: u8 = lower[1..]
                .parse()
                .map_err(|_| anyhow!("未知功能键: {}", s))?;
            KeyCode::F(n)
        }
        _ => {
            let mut chars = s.chars();
            let ch = chars.next().ok_or_else(|| anyhow!("主键不能为空"))?;
            if chars.next().is_some() {
                return Err(anyhow!("主键必须是单个字符或命名键: {}", s));
            }
            let ch = if modifiers.contains(KeyModifiers::CONTROL) && ch.is_ascii_uppercase() {
                ch.to_ascii_lowercase()
            } else {
                ch
            };
            KeyCode::Char(ch)
        }
    };
    Ok(code)
}

pub(super) fn key_code_to_string(code: KeyCode) -> String {
    match code {
        KeyCode::Esc => "Esc".to_string(),
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::BackTab => "BackTab".to_string(),
        KeyCode::Backspace => "Backspace".to_string(),
        KeyCode::Char(' ') => "Space".to_string(),
        KeyCode::Char(ch) => ch.to_string(),
        KeyCode::Up => "Up".to_string(),
        KeyCode::Down => "Down".to_string(),
        KeyCode::Left => "Left".to_string(),
        KeyCode::Right => "Right".to_string(),
        KeyCode::Home => "Home".to_string(),
        KeyCode::End => "End".to_string(),
        KeyCode::PageUp => "PageUp".to_string(),
        KeyCode::PageDown => "PageDown".to_string(),
        KeyCode::F(n) => format!("F{}", n),
        other => format!("{:?}", other),
    }
}
