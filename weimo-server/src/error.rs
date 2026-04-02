use axum::{
    Json,
    response::{IntoResponse, Response},
};
use http::StatusCode;
use serde_json::json;
use std::io;
use thiserror::Error;

use crate::data::MemoId;
use crate::treebag::TreeError;

#[derive(Error, Debug)]
pub enum WeimoError {
    #[error("用户名 '{0}' 不合法")]
    InvalidUsername(String),

    #[error("用户 '{0}' 已存在")]
    UserAlreadyExists(String),

    #[error("用户 '{0}' 不存在")]
    UserNotFound(String),

    #[error("笔记 '{0}' 不存在")]
    MemoNotFound(MemoId),

    #[error("搜索条件不合法: {0}")]
    InvalidSearchQuery(String),

    #[error("写入数据库失败")]
    WriteError(io::Error),

    #[error("读取数据库失败")]
    ReadError(io::Error),

    #[error("树操作错误: {0}")]
    TreeError(String),

    #[error("JWT编码错误: {0}")]
    JwtEncodeError(jsonwebtoken::errors::Error),

    #[error("无效的用户名或密码")]
    InvalidPassword,

    #[error("无效的令牌")]
    InvalidToken,
}

pub type WeimoResult<T> = Result<T, WeimoError>;

impl From<TreeError> for WeimoError {
    fn from(value: TreeError) -> Self {
        match value {
            TreeError::MergeError(msg) | TreeError::PathError(msg) => WeimoError::TreeError(msg),
        }
    }
}

// 将 WeimoError 转换为 HTTP 响应
impl IntoResponse for WeimoError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            WeimoError::UserAlreadyExists(username) => {
                (StatusCode::CONFLICT, format!("用户名 {username} 已存在"))
            }
            WeimoError::UserNotFound(username) => {
                (StatusCode::NOT_FOUND, format!("用户 {username} 不存在"))
            }
            WeimoError::InvalidUsername(username) => {
                (StatusCode::BAD_REQUEST, format!("用户名 {username} 不合法"))
            }
            WeimoError::MemoNotFound(memo_id) => {
                (StatusCode::NOT_FOUND, format!("笔记 {memo_id} 不存在"))
            }
            WeimoError::InvalidSearchQuery(msg) => {
                (StatusCode::BAD_REQUEST, format!("无效的搜索条件: {msg}"))
            }
            WeimoError::WriteError(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("写入数据库失败: {e}"),
            ),
            WeimoError::ReadError(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("读取数据库失败: {e}"),
            ),
            WeimoError::TreeError(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("树操作错误: {e}"),
            ),
            WeimoError::JwtEncodeError(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("JWT编码错误: {e}"),
            ),
            WeimoError::InvalidPassword => (StatusCode::UNAUTHORIZED, "密码错误".to_string()),
            WeimoError::InvalidToken => (StatusCode::UNAUTHORIZED, "无效的令牌".to_string()),
        };

        let body = Json(json!({
            "error": error_message,
        }));
        (status, body).into_response()
    }
}
