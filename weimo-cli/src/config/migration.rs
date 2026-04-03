use std::path::Path;

use anyhow::Result;

use super::paths::write_config_file;
use super::{LEGACY_MEMO_OPEN_PREVIEW_BINDING, MEMO_OPEN_PREVIEW_BINDING};

pub(super) fn migrate_legacy_open_preview_binding(path: &Path, data: String) -> Result<String> {
    if !uses_legacy_open_preview_binding(&data) || !data.contains(LEGACY_MEMO_OPEN_PREVIEW_BINDING)
    {
        return Ok(data);
    }

    let migrated = data.replacen(
        LEGACY_MEMO_OPEN_PREVIEW_BINDING,
        MEMO_OPEN_PREVIEW_BINDING,
        1,
    );
    if migrated != data {
        write_config_file(path, &migrated)?;
    }
    Ok(migrated)
}

fn uses_legacy_open_preview_binding(data: &str) -> bool {
    let Ok(value) = toml::from_str::<toml::Value>(data) else {
        return false;
    };

    value
        .get("keymap")
        .and_then(|value| value.get("main"))
        .and_then(|value| value.get("memos"))
        .and_then(|value| value.get("open_preview"))
        .and_then(|value| value.get("default"))
        .and_then(toml::Value::as_array)
        .is_some_and(|items| {
            items.len() == 2
                && items.first().and_then(toml::Value::as_str) == Some("Space")
                && items.get(1).and_then(toml::Value::as_str) == Some("Enter")
        })
}
