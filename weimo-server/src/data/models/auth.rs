use serde::{Deserialize, Serialize};

/// 用户登录信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLogin {
    pub username: String,
    pub password: String,
}

/// 认证响应体结构体
#[derive(Debug, Serialize, Deserialize)]
pub struct Token {
    pub token: String,
    pub token_type: String,
}
