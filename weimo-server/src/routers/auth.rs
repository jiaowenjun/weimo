use std::env;

use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use time::Duration;
use tower_cookies::cookie::SameSite;
use tower_cookies::{Cookie, Cookies};

use crate::data::{Claims, Token, UserCreate, UserLogin, UserView};
use crate::data::{MemoDb, UserDb};
use crate::error::{WeimoError, WeimoResult};
use crate::routers::AppState;

pub fn auth_router<U: UserDb + 'static, M: MemoDb + 'static>(state: AppState<U, M>) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh_access_token))
        .with_state(state)
}

/// 注册新用户
async fn register<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    Json(info): Json<UserCreate>,
) -> WeimoResult<Json<UserView>> {
    tracing::info!("收到注册请求: username={}", info.username);

    if state.user_exists(&info.username).await {
        tracing::warn!("注册失败，用户名已存在");
        return Err(WeimoError::UserAlreadyExists(info.username));
    }

    let user = state.create_user(info).await?;
    tracing::info!("注册成功");
    Ok(Json(user.into()))
}

/// 登录并获取访问令牌
async fn login<U: UserDb, M: MemoDb>(
    cookies: Cookies,
    State(state): State<AppState<U, M>>,
    Json(info): Json<UserLogin>,
) -> WeimoResult<Json<Token>> {
    tracing::info!("收到登录请求: username={}", info.username);

    if !state.user_exists(&info.username).await {
        tracing::warn!("登录失败，用户不存在");
        return Err(WeimoError::UserNotFound(info.username));
    }

    let user = state.get_user(&info.username).await?;

    if !user.verify_password(&info.password) {
        tracing::warn!("登录失败，密码错误");
        return Err(WeimoError::InvalidPassword);
    }

    let access_token = Claims::create_access_token(user.username())?;
    let refresh_token = Claims::create_refresh_token(user.username())?;

    tracing::info!("登录成功");

    cookies.add(
        Cookie::build(("refresh_token", refresh_token))
            .http_only(true)
            .path("/")
            .same_site(SameSite::Lax)
            .secure(refresh_cookie_secure())
            .max_age(Duration::days(30))
            .build(),
    );

    Ok(Json(Token {
        token: access_token,
        token_type: "Bearer".to_string(),
    }))
}

/// 刷新访问令牌
async fn refresh_access_token<U: UserDb, M: MemoDb>(
    cookies: Cookies,
    State(state): State<AppState<U, M>>,
) -> WeimoResult<Json<Token>> {
    let Some(refresh_token) = cookies.get("refresh_token") else {
        tracing::warn!("访问令牌刷新请求失败，未找到 refresh_token");
        return Err(WeimoError::InvalidToken);
    };

    let claims = Claims::decode_allow_expired(refresh_token.value())?;
    tracing::info!("收到访问令牌刷新请求: username={}", claims.sub);

    if claims.is_expired() {
        tracing::warn!("刷新令牌已过期");
        return Err(WeimoError::InvalidToken);
    }

    let user = state.get_user(&claims.sub).await?;

    tracing::debug!("创建新访问令牌");
    let token = Claims::create_access_token(user.username())?;

    tracing::info!("刷新令牌成功");
    Ok(Json(Token {
        token,
        token_type: "Bearer".to_string(),
    }))
}

fn refresh_cookie_secure() -> bool {
    matches!(
        env::var("WEIMO_COOKIE_SECURE")
            .ok()
            .as_deref()
            .map(str::trim),
        Some("1" | "true" | "TRUE" | "yes" | "YES")
    )
}
