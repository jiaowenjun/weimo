use std::{env, path::Path};

use axum::{Router, routing::get};
use clap::Parser;
use tower_cookies::CookieManagerLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

mod data;
mod error;
mod routers;

use data::{Claims, DataManager, MdDb};
use routers::{AppState, auth_router, cors, me_router, memo_router, tag_router};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Storage directory path
    #[arg(long, default_value = "~/workspace/memos")]
    storage: String,
}

#[tokio::main]
async fn main() {
    // 配置日志系统
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args = Args::parse();

    // 展开存储路径中的 ~ 符号
    let storage_path = shellexpand::tilde(&args.storage).to_string();
    tracing::info!("启动服务器，存储路径: {}", storage_path);

    let jwt_secret = load_jwt_secret(&storage_path).await.unwrap();
    Claims::init_secret(jwt_secret);

    let state = AppState::new(
        DataManager::new(MdDb::new(&storage_path).await)
            .await
            .unwrap(),
    );
    tracing::debug!("数据管理器初始化完成");

    let app = Router::new()
        .route(
            "/health",
            get(|| async {
                tracing::debug!("健康检查请求");
                "OK"
            }),
        )
        .nest("/auth", auth_router(state.clone()))
        .nest("/me", me_router(state.clone()))
        .nest("/memo", memo_router(state.clone()))
        .nest("/tag", tag_router(state.clone()))
        .layer(CookieManagerLayer::new())
        .layer(cors());
    tracing::debug!("路由配置完成");

    tracing::info!("Weimo API 服务器运行在 0.0.0.0:8000");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn load_jwt_secret(storage_path: &str) -> std::io::Result<String> {
    if let Ok(secret) = env::var("WEIMO_JWT_SECRET") {
        let secret = secret.trim().to_string();
        if !secret.is_empty() {
            tracing::info!("使用环境变量 WEIMO_JWT_SECRET");
            return Ok(secret);
        }
    }

    let secret_path = Path::new(storage_path).join(".jwt_secret");
    if let Ok(secret) = tokio::fs::read_to_string(&secret_path).await {
        let secret = secret.trim().to_string();
        if !secret.is_empty() {
            tracing::info!("使用存储目录中的 JWT secret");
            return Ok(secret);
        }
    }

    tokio::fs::create_dir_all(storage_path).await?;
    let secret = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    tokio::fs::write(&secret_path, &secret).await?;
    tracing::warn!("已生成新的 JWT secret: {}", secret_path.display());
    Ok(secret)
}
