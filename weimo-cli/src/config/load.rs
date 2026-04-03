use std::env;
use std::fs;

use anyhow::{Context, Result};
use url::Url;

use super::migration::migrate_legacy_open_preview_binding;
use super::paths::{config_file, write_config_file};
use super::{AppConfig, DEFAULT_CONFIG_TOML};

pub fn load_or_init_config() -> Result<AppConfig> {
    let path = config_file()?;
    let data = match fs::read_to_string(&path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            write_config_file(&path, DEFAULT_CONFIG_TOML)?;
            return toml::from_str(DEFAULT_CONFIG_TOML).context("解析默认配置模板失败");
        }
        Err(e) => return Err(e).with_context(|| format!("读取配置文件失败: {}", path.display())),
    };
    let data = migrate_legacy_open_preview_binding(&path, data)?;
    toml::from_str::<AppConfig>(&data)
        .with_context(|| format!("解析配置文件失败: {}", path.display()))
}

pub fn resolved_base_url(cfg: &AppConfig) -> Result<Url> {
    if let Ok(v) = env::var("WEIMO_API_BASE_URL")
        && !v.trim().is_empty()
    {
        return normalize_base_url(&v).context("WEIMO_API_BASE_URL 不是合法 URL");
    }
    if let Some(v) = cfg.api.base_url.as_deref()
        && !v.trim().is_empty()
    {
        return normalize_base_url(v).context("配置文件 api.base_url 不是合法 URL");
    }
    normalize_base_url("http://localhost:8000").context("默认 base_url 不是合法 URL")
}

fn normalize_base_url(raw: &str) -> Result<Url> {
    let mut base_url = Url::parse(raw).context("不是合法 URL")?;
    if !base_url.as_str().ends_with('/') {
        base_url = Url::parse(&format!("{}/", base_url)).context("无法标准化 base url")?;
    }
    Ok(base_url)
}
