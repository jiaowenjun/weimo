mod auth;
mod cors;
mod me;
mod memo;
mod state;
mod tag;

use axum::{Router, routing::get};
use tower_cookies::CookieManagerLayer;

use crate::data::{MemoDb, UserDb};

pub use state::AppState;

use auth::auth_router;
use cors::cors;
use me::me_router;
use memo::memo_router;
use tag::tag_router;

pub fn app_router<U: UserDb + 'static, M: MemoDb + 'static>(state: AppState<U, M>) -> Router {
    let cors_layer = cors(state.config());

    Router::new()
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
        .nest("/tag", tag_router(state))
        .layer(CookieManagerLayer::new())
        .layer(cors_layer)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use axum::{
        body::{Body, to_bytes},
        http::{Method, Request, StatusCode, header},
    };
    use serde::de::DeserializeOwned;
    use serde_json::json;
    use tempfile::TempDir;
    use tower::ServiceExt;

    use super::*;
    use crate::config::ServerConfig;
    use crate::data::{DataManager, MdDb, Memo, MemoCreate, MemoId, Token, UserCreate, UserView};

    struct TestApp {
        app: Router,
        storage_dir: TempDir,
    }

    struct AuthSession {
        access_token: String,
        refresh_cookie: String,
    }

    async fn setup_test_app() -> TestApp {
        let storage_dir = tempfile::tempdir().expect("应能创建临时目录");
        let db = MdDb::new(storage_dir.path()).await;
        let manager = DataManager::new(db).await.expect("应能初始化数据管理器");
        let state = AppState::new(
            manager,
            ServerConfig {
                storage_path: storage_dir.path().display().to_string(),
                bind_host: "127.0.0.1".to_string(),
                bind_port: 8000,
                refresh_cookie_secure: false,
                cors_allowed_origins: vec!["http://localhost:3000".to_string()],
            },
        );

        TestApp {
            app: app_router(state),
            storage_dir,
        }
    }

    async fn send(app: &Router, request: Request<Body>) -> axum::response::Response {
        app.clone()
            .oneshot(request)
            .await
            .expect("路由请求应成功执行")
    }

    fn build_request(
        method: Method,
        uri: &str,
        access_token: Option<&str>,
        cookie: Option<&str>,
        body: Option<Vec<u8>>,
    ) -> Request<Body> {
        let mut builder = Request::builder().method(method).uri(uri);

        if let Some(token) = access_token {
            builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }

        if let Some(cookie) = cookie {
            builder = builder.header(header::COOKIE, cookie);
        }

        if body.is_some() {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
        }

        builder
            .body(body.map(Body::from).unwrap_or_else(Body::empty))
            .expect("应能构造 HTTP 请求")
    }

    async fn json_body<T: DeserializeOwned>(response: axum::response::Response) -> T {
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("应能读取响应体");
        serde_json::from_slice(&bytes).expect("响应体应为合法 JSON")
    }

    fn refresh_cookie(response: &axum::response::Response) -> String {
        response
            .headers()
            .get(header::SET_COOKIE)
            .expect("登录响应应返回 refresh_token cookie")
            .to_str()
            .expect("Set-Cookie 应为合法字符串")
            .split(';')
            .next()
            .expect("Set-Cookie 应包含 cookie 值")
            .to_string()
    }

    async fn authenticate(app: &Router) -> AuthSession {
        let register_response = send(
            app,
            build_request(
                Method::POST,
                "/auth/register",
                None,
                None,
                Some(
                    serde_json::to_vec(&UserCreate {
                        username: "alice".to_string(),
                        password: "secret".to_string(),
                        nickname: Some("Alice".to_string()),
                    })
                    .expect("注册请求应能序列化"),
                ),
            ),
        )
        .await;
        assert_eq!(register_response.status(), StatusCode::OK);

        let registered_user: UserView = json_body(register_response).await;
        assert_eq!(
            registered_user,
            UserView {
                username: "alice".to_string(),
                nickname: "Alice".to_string(),
            }
        );

        let login_response = send(
            app,
            build_request(
                Method::POST,
                "/auth/login",
                None,
                None,
                Some(
                    serde_json::to_vec(&json!({
                        "username": "alice",
                        "password": "secret"
                    }))
                    .expect("登录请求应能序列化"),
                ),
            ),
        )
        .await;
        assert_eq!(login_response.status(), StatusCode::OK);

        let refresh_cookie = refresh_cookie(&login_response);
        let token: Token = json_body(login_response).await;

        AuthSession {
            access_token: token.token,
            refresh_cookie,
        }
    }

    async fn create_memo(app: &Router, access_token: &str, tags: &[&str], content: &str) -> MemoId {
        let response = send(
            app,
            build_request(
                Method::POST,
                "/memo",
                Some(access_token),
                None,
                Some(
                    serde_json::to_vec(&MemoCreate {
                        content: content.to_string(),
                        tags: tags.iter().map(|tag| (*tag).to_string()).collect(),
                    })
                    .expect("创建 memo 请求应能序列化"),
                ),
            ),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        json_body(response).await
    }

    async fn get_me(app: &Router, access_token: &str) -> UserView {
        let response = send(
            app,
            build_request(Method::GET, "/me", Some(access_token), None, None),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        json_body(response).await
    }

    async fn get_memo(app: &Router, access_token: &str, memo_id: MemoId) -> Memo {
        let response = send(
            app,
            build_request(
                Method::GET,
                &format!("/memo/{memo_id}"),
                Some(access_token),
                None,
                None,
            ),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        json_body(response).await
    }

    #[tokio::test]
    async fn register_login_me_and_refresh_flow_works() {
        let test_app = setup_test_app().await;
        let session = authenticate(&test_app.app).await;

        let me = get_me(&test_app.app, &session.access_token).await;
        assert_eq!(
            me,
            UserView {
                username: "alice".to_string(),
                nickname: "Alice".to_string(),
            }
        );

        let refresh_response = send(
            &test_app.app,
            build_request(
                Method::POST,
                "/auth/refresh",
                None,
                Some(&session.refresh_cookie),
                None,
            ),
        )
        .await;
        assert_eq!(refresh_response.status(), StatusCode::OK);

        let refreshed_token: Token = json_body(refresh_response).await;
        assert_eq!(refreshed_token.token_type, "Bearer");
        assert!(!refreshed_token.token.is_empty());
    }

    #[tokio::test]
    async fn patch_me_accepts_structured_json_body() {
        let test_app = setup_test_app().await;
        let session = authenticate(&test_app.app).await;

        let response = send(
            &test_app.app,
            build_request(
                Method::PATCH,
                "/me",
                Some(&session.access_token),
                None,
                Some(
                    serde_json::to_vec(&json!({
                        "nickname": "Alice Updated"
                    }))
                    .expect("昵称更新请求应能序列化"),
                ),
            ),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let me = get_me(&test_app.app, &session.access_token).await;
        assert_eq!(me.nickname, "Alice Updated");
    }

    #[tokio::test]
    async fn patch_me_legacy_route_still_works() {
        let test_app = setup_test_app().await;
        let session = authenticate(&test_app.app).await;

        let response = send(
            &test_app.app,
            build_request(
                Method::PATCH,
                "/me/alice-legacy",
                Some(&session.access_token),
                None,
                None,
            ),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let me = get_me(&test_app.app, &session.access_token).await;
        assert_eq!(me.nickname, "alice-legacy");
    }

    #[tokio::test]
    async fn put_tag_accepts_structured_and_legacy_payloads() {
        let test_app = setup_test_app().await;
        let session = authenticate(&test_app.app).await;
        let memo_id = create_memo(
            &test_app.app,
            &session.access_token,
            &["work/rust", "life"],
            "Rename tag test",
        )
        .await;

        let structured_response = send(
            &test_app.app,
            build_request(
                Method::PUT,
                "/tag/work|rust",
                Some(&session.access_token),
                None,
                Some(
                    serde_json::to_vec(&json!({
                        "new_tag": "work/backend"
                    }))
                    .expect("结构化标签更新请求应能序列化"),
                ),
            ),
        )
        .await;
        assert_eq!(structured_response.status(), StatusCode::OK);

        let memo = get_memo(&test_app.app, &session.access_token, memo_id).await;
        assert!(memo.tags().iter().any(|tag| tag == "work/backend"));
        assert!(memo.tags().iter().all(|tag| tag != "work/rust"));

        let legacy_response = send(
            &test_app.app,
            build_request(
                Method::PUT,
                "/tag/work|backend",
                Some(&session.access_token),
                None,
                Some(serde_json::to_vec("work/platform").expect("兼容标签更新请求应能序列化")),
            ),
        )
        .await;
        assert_eq!(legacy_response.status(), StatusCode::OK);

        let memo = get_memo(&test_app.app, &session.access_token, memo_id).await;
        assert!(memo.tags().iter().any(|tag| tag == "work/platform"));
        assert!(memo.tags().iter().all(|tag| tag != "work/backend"));
    }

    #[tokio::test]
    async fn delete_me_removes_user_storage_directory() {
        let test_app = setup_test_app().await;
        let session = authenticate(&test_app.app).await;
        create_memo(
            &test_app.app,
            &session.access_token,
            &["cleanup/check"],
            "Account cleanup test",
        )
        .await;

        let user_dir = test_app.storage_dir.path().join(Path::new("alice"));
        assert!(user_dir.exists(), "创建 memo 后应生成用户目录");

        let delete_response = send(
            &test_app.app,
            build_request(
                Method::DELETE,
                "/me",
                Some(&session.access_token),
                None,
                None,
            ),
        )
        .await;
        assert_eq!(delete_response.status(), StatusCode::OK);

        let deleted_user: UserView = json_body(delete_response).await;
        assert_eq!(deleted_user.username, "alice");
        assert!(!user_dir.exists(), "删除账号后应同步清理该用户的 memo 目录");
    }
}
