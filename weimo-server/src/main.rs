use axum::{Router, routing::get};
use clap::Parser;
use tower_cookies::CookieManagerLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod data;
mod error;
mod routers;

use data::{DataManager, MdDb};
use routers::{AppState, auth_router, cors, me_router, memo_router, tag_router};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Storage directory path
    #[arg(long, default_value = "~/workspace/weimo/memos")]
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
