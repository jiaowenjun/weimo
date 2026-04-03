use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::APP_DIR_NAME;

pub(super) fn config_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

fn config_dir() -> Result<PathBuf> {
    named_config_dir(APP_DIR_NAME)
}

fn named_config_dir(app_dir_name: &str) -> Result<PathBuf> {
    if let Ok(v) = env::var("XDG_CONFIG_HOME")
        && !v.trim().is_empty()
    {
        return Ok(PathBuf::from(v).join(app_dir_name));
    }
    let home = env::var("HOME").context("未设置 HOME 环境变量")?;
    Ok(PathBuf::from(home).join(".config").join(app_dir_name))
}

pub(super) fn write_config_file(path: &Path, data: &str) -> Result<()> {
    let parent = path
        .parent()
        .map(|p| p.to_path_buf())
        .context("无法获取配置文件目录")?;
    fs::create_dir_all(&parent)
        .with_context(|| format!("创建配置文件目录失败: {}", parent.display()))?;

    let tmp = path.with_extension("toml.tmp");

    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;

        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)
            .with_context(|| format!("打开临时配置文件失败: {}", tmp.display()))?;
        f.write_all(data.as_bytes())
            .with_context(|| format!("写入临时配置文件失败: {}", tmp.display()))?;
        f.sync_all()
            .with_context(|| format!("同步临时配置文件失败: {}", tmp.display()))?;
    }

    #[cfg(not(unix))]
    {
        fs::write(&tmp, data.as_bytes())
            .with_context(|| format!("写入临时配置文件失败: {}", tmp.display()))?;
    }

    fs::rename(&tmp, path).with_context(|| format!("替换配置文件失败: {}", path.display()))?;
    Ok(())
}
