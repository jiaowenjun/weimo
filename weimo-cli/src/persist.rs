use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::application::{Session, SessionStore};
use anyhow::{Context, Result};
use async_trait::async_trait;

const APP_DIR_NAME: &str = "weimo-cli";
const LEGACY_APP_DIR_NAME: &str = "weimo-tui";

pub struct FsSessionStore;

impl Default for FsSessionStore {
    fn default() -> Self {
        Self
    }
}

#[async_trait]
impl SessionStore for FsSessionStore {
    async fn load(&self) -> Result<Option<Session>> {
        tokio::task::spawn_blocking(load_session).await?
    }

    async fn save(&self, session: &Session) -> Result<()> {
        let session = session.clone();
        tokio::task::spawn_blocking(move || save_session(&session)).await?
    }

    async fn clear(&self) -> Result<()> {
        tokio::task::spawn_blocking(clear_session).await?
    }
}

pub fn load_session() -> Result<Option<Session>> {
    let path = session_file()?;
    let (data, source_path) = match fs::read(&path) {
        Ok(v) => (v, path.clone()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let legacy_path = legacy_session_file()?;
            match fs::read(&legacy_path) {
                Ok(v) => (v, legacy_path),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(err) => {
                    return Err(err).with_context(|| {
                        format!("读取 session 文件失败: {}", legacy_path.display())
                    });
                }
            }
        }
        Err(e) => {
            return Err(e).with_context(|| format!("读取 session 文件失败: {}", path.display()));
        }
    };
    let session: Session = serde_json::from_slice(&data)
        .with_context(|| format!("解析 session 文件失败: {}", source_path.display()))?;
    if source_path != path {
        save_session(&session)?;
    }
    Ok(Some(session))
}

pub fn save_session(session: &Session) -> Result<()> {
    let path = session_file()?;
    let dir = path
        .parent()
        .map(|p| p.to_path_buf())
        .context("无法获取 session 目录")?;
    fs::create_dir_all(&dir)
        .with_context(|| format!("创建 session 目录失败: {}", dir.display()))?;

    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_vec_pretty(session).context("序列化 session 失败")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)
            .with_context(|| format!("打开临时 session 文件失败: {}", tmp.display()))?;
        use std::io::Write;
        f.write_all(&data)
            .with_context(|| format!("写入临时 session 文件失败: {}", tmp.display()))?;
        f.sync_all()
            .with_context(|| format!("同步临时 session 文件失败: {}", tmp.display()))?;
    }

    #[cfg(not(unix))]
    {
        fs::write(&tmp, &data)
            .with_context(|| format!("写入临时 session 文件失败: {}", tmp.display()))?;
    }

    fs::rename(&tmp, &path)
        .with_context(|| format!("替换 session 文件失败: {}", path.display()))?;
    Ok(())
}

pub fn clear_session() -> Result<()> {
    remove_optional_file(&session_file()?)?;
    remove_optional_file(&legacy_session_file()?)
}

fn session_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("session.json"))
}

fn legacy_session_file() -> Result<PathBuf> {
    Ok(legacy_config_dir()?.join("session.json"))
}

fn config_dir() -> Result<PathBuf> {
    named_config_dir(APP_DIR_NAME)
}

fn legacy_config_dir() -> Result<PathBuf> {
    named_config_dir(LEGACY_APP_DIR_NAME)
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

fn remove_optional_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("删除 session 文件失败: {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use serial_test::serial;
    use tempfile::tempdir;

    use super::*;

    fn set_env(key: &str, value: Option<&str>) -> Option<String> {
        let prev = std::env::var(key).ok();
        match value {
            Some(v) => unsafe { std::env::set_var(key, v) },
            None => unsafe { std::env::remove_var(key) },
        }
        prev
    }

    fn restore_env(key: &str, prev: Option<String>) {
        match prev {
            Some(v) => unsafe { std::env::set_var(key, v) },
            None => unsafe { std::env::remove_var(key) },
        }
    }

    #[test]
    #[serial]
    fn config_dir_prefers_xdg_config_home() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let got = config_dir().unwrap();

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);

        assert_eq!(got, xdg.path().join(APP_DIR_NAME));
    }

    #[test]
    #[serial]
    fn config_dir_falls_back_to_home() {
        let home = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", None);
        let prev_home = set_env("HOME", Some(home.path().to_str().unwrap()));

        let got = config_dir().unwrap();

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);

        assert_eq!(got, home.path().join(".config").join(APP_DIR_NAME));
    }

    #[test]
    #[serial]
    fn load_session_returns_none_when_missing() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let got = load_session().unwrap();

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);

        assert!(got.is_none());
    }

    #[test]
    #[serial]
    fn save_and_load_session_roundtrip() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let session = Session {
            version: 1,
            base_url: "http://localhost:8000/".to_string(),
            username: "alice".to_string(),
            refresh_token: "rt".to_string(),
        };
        save_session(&session).unwrap();
        let got = load_session().unwrap().unwrap();

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);

        assert_eq!(got.version, 1);
        assert_eq!(got.base_url, "http://localhost:8000/");
        assert_eq!(got.username, "alice");
        assert_eq!(got.refresh_token, "rt");
    }

    #[test]
    #[serial]
    fn load_session_reads_and_migrates_legacy_session() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let session = Session {
            version: 1,
            base_url: "http://localhost:8000/".to_string(),
            username: "alice".to_string(),
            refresh_token: "rt".to_string(),
        };
        let legacy_path = xdg.path().join(LEGACY_APP_DIR_NAME).join("session.json");
        std::fs::create_dir_all(legacy_path.parent().unwrap()).unwrap();
        std::fs::write(&legacy_path, serde_json::to_vec_pretty(&session).unwrap()).unwrap();

        let got = load_session().unwrap().unwrap();

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);

        assert_eq!(got.username, "alice");
        assert!(xdg.path().join(APP_DIR_NAME).join("session.json").exists());
    }

    #[test]
    #[serial]
    fn clear_session_is_idempotent() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        clear_session().unwrap();
        let session = Session {
            version: 1,
            base_url: "http://localhost:8000/".to_string(),
            username: "alice".to_string(),
            refresh_token: "rt".to_string(),
        };
        save_session(&session).unwrap();
        clear_session().unwrap();
        let got = load_session().unwrap();

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);

        assert!(got.is_none());
    }

    #[test]
    #[serial]
    fn clear_session_also_removes_legacy_file() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let legacy_path = xdg.path().join(LEGACY_APP_DIR_NAME).join("session.json");
        std::fs::create_dir_all(legacy_path.parent().unwrap()).unwrap();
        std::fs::write(&legacy_path, b"{}").unwrap();

        clear_session().unwrap();

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);

        assert!(!legacy_path.exists());
    }
}
