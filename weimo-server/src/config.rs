use std::env;

use clap::Parser;

const DEFAULT_STORAGE: &str = "~/workspace/memos";
const DEFAULT_HOST: &str = "0.0.0.0";
const DEFAULT_PORT: u16 = 8000;
const DEFAULT_CORS_ORIGINS: [&str; 12] = [
    "http://localhost:3000",
    "http://localhost:3001",
    "http://127.0.0.1:3000",
    "http://127.0.0.1:3001",
    "http://localhost:5173",
    "http://localhost:5174",
    "http://127.0.0.1:5173",
    "http://127.0.0.1:5174",
    "http://localhost:4173",
    "http://localhost:4174",
    "http://127.0.0.1:4173",
    "http://127.0.0.1:4174",
];

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Storage directory path
    #[arg(long, default_value = DEFAULT_STORAGE)]
    storage: String,
    /// Bind host
    #[arg(long)]
    host: Option<String>,
    /// Bind port
    #[arg(long)]
    port: Option<u16>,
    /// Explicitly allowed CORS origin, can be passed multiple times
    #[arg(long = "cors-origin")]
    cors_origins: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub storage_path: String,
    pub bind_host: String,
    pub bind_port: u16,
    pub refresh_cookie_secure: bool,
    pub cors_allowed_origins: Vec<String>,
}

impl ServerConfig {
    pub fn load() -> Self {
        let args = Args::parse();
        let storage_path = shellexpand::tilde(&args.storage).to_string();
        let bind_host = args
            .host
            .or_else(|| env::var("WEIMO_HOST").ok())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_HOST.to_string());
        let bind_port = args
            .port
            .or_else(|| {
                env::var("WEIMO_PORT")
                    .ok()
                    .and_then(|value| value.parse().ok())
            })
            .unwrap_or(DEFAULT_PORT);
        let cors_allowed_origins = if !args.cors_origins.is_empty() {
            args.cors_origins
        } else {
            env::var("WEIMO_CORS_ORIGINS")
                .ok()
                .map(|value| {
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|origin| !origin.is_empty())
                        .map(ToOwned::to_owned)
                        .collect::<Vec<_>>()
                })
                .filter(|origins| !origins.is_empty())
                .unwrap_or_else(|| {
                    DEFAULT_CORS_ORIGINS
                        .into_iter()
                        .map(ToOwned::to_owned)
                        .collect()
                })
        };

        Self {
            storage_path,
            bind_host,
            bind_port,
            refresh_cookie_secure: env_flag("WEIMO_COOKIE_SECURE"),
            cors_allowed_origins,
        }
    }

    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.bind_host, self.bind_port)
    }
}

fn env_flag(key: &str) -> bool {
    matches!(
        env::var(key).ok().as_deref().map(str::trim),
        Some("1" | "true" | "TRUE" | "yes" | "YES")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_addr_formats_host_and_port() {
        let config = ServerConfig {
            storage_path: "/tmp/memos".to_string(),
            bind_host: "127.0.0.1".to_string(),
            bind_port: 8080,
            refresh_cookie_secure: true,
            cors_allowed_origins: vec![],
        };

        assert_eq!(config.bind_addr(), "127.0.0.1:8080");
    }
}
