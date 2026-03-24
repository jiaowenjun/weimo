//! 用户数据模型
//!
//! 本模块包含与用户相关的数据结构和操作，包括用户的创建、查询等功能。
//! 提供了用户数据模型(`User`)和用户操作的错误处理(`UserError`)。

use serde::{Deserialize, Serialize};

const HASH_COST: u32 = 8;
const USERNAME_MAX_LEN: usize = 32;

/// 创建新用户所需信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreate {
    /// 用户名，作为唯一标识符
    pub username: String,
    /// 密码
    pub password: String,
    /// 可选昵称，默认使用用户名为昵称
    pub nickname: Option<String>,
}

/// 用户数据模型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    username: String,
    hashed_password: String,
    nickname: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserView {
    pub username: String,
    pub nickname: String,
}

impl User {
    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn nickname(&self) -> &str {
        &self.nickname
    }

    pub fn verify_password(&self, password: &str) -> bool {
        bcrypt::verify(password, &self.hashed_password).unwrap_or(false)
    }

    pub fn set_nickname(&mut self, nickname: &str) {
        self.nickname = nickname.to_string();
    }

    pub fn validate_username(username: &str) -> crate::error::WeimoResult<()> {
        let valid = !username.is_empty()
            && username.len() <= USERNAME_MAX_LEN
            && username
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'));

        if valid {
            Ok(())
        } else {
            Err(crate::error::WeimoError::InvalidUsername(
                username.to_string(),
            ))
        }
    }

    pub fn create(info: UserCreate) -> Self {
        let nickname = info.nickname.unwrap_or_else(|| info.username.clone());
        Self {
            username: info.username,
            hashed_password: bcrypt::hash(&info.password, HASH_COST)
                .unwrap_or_else(|_| panic!("密码 {} 哈希化失败", info.password)),
            nickname,
        }
    }
}

impl From<&User> for UserView {
    fn from(value: &User) -> Self {
        Self {
            username: value.username.clone(),
            nickname: value.nickname.clone(),
        }
    }
}

impl From<User> for UserView {
    fn from(value: User) -> Self {
        Self::from(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试用户创建
    #[test]
    fn test_create_user_with_nickname() {
        // 准备测试数据，包含昵称
        let info = UserCreate {
            username: "test_user".to_string(),
            password: "hashed_password_123".to_string(),
            nickname: Some("测试用户".to_string()),
        };

        // 创建用户
        let user = User::create(info);

        // 验证用户信息是否正确
        assert_eq!(user.username(), "test_user");
        assert_eq!(user.nickname(), "测试用户");
    }

    /// 测试不提供昵称时默认使用用户名作为昵称
    #[test]
    fn test_create_user_without_nickname() {
        // 准备测试数据，不包含昵称
        let info = UserCreate {
            username: "no_nickname_user".to_string(),
            password: "password_456".to_string(),
            nickname: None,
        };

        // 创建用户
        let user = User::create(info);

        // 验证用户信息，昵称应默认为用户名
        assert_eq!(user.username(), "no_nickname_user");
        assert_eq!(user.nickname(), "no_nickname_user");
    }

    #[test]
    fn test_validate_username_accepts_safe_ascii_names() {
        assert!(User::validate_username("alice_01").is_ok());
        assert!(User::validate_username("weimo-user").is_ok());
    }

    #[test]
    fn test_validate_username_rejects_unsafe_names() {
        assert!(User::validate_username("").is_err());
        assert!(User::validate_username("../admin").is_err());
        assert!(User::validate_username("a/b").is_err());
        assert!(User::validate_username("中").is_err());
    }

    /// 测试修改用户昵称
    #[test]
    fn test_set_nickname() {
        // 创建一个用户
        let info = UserCreate {
            username: "nickname_user".to_string(),
            password: "password_789".to_string(),
            nickname: Some("原昵称".to_string()),
        };

        // 创建用户并修改昵称
        let mut user = User::create(info);
        assert_eq!(user.nickname(), "原昵称");

        // 修改昵称
        user.set_nickname("新昵称");

        // 验证昵称是否成功修改
        assert_eq!(user.nickname(), "新昵称");
    }

    /// 测试序列化和反序列化
    #[test]
    fn test_serialization() {
        // 创建用户
        let info = UserCreate {
            username: "serialize_user".to_string(),
            password: "password_abc".to_string(),
            nickname: Some("可序列化用户".to_string()),
        };
        let user = User::create(info);

        // 序列化为JSON
        let serialized = serde_json::to_string(&user).expect("序列化失败");

        // 从JSON反序列化
        let deserialized: User = serde_json::from_str(&serialized).expect("反序列化失败");

        // 验证反序列化后的用户信息
        assert_eq!(deserialized.username(), "serialize_user");
        assert_eq!(deserialized.nickname(), "可序列化用户");
    }

    /// 测试 DbCreateUserInfo 的序列化和反序列化
    #[test]
    fn test_create_user_info_serialization() {
        // 创建用户信息
        let info = UserCreate {
            username: "info_user".to_string(),
            password: "password_def".to_string(),
            nickname: Some("信息用户".to_string()),
        };

        // 序列化
        let serialized = serde_json::to_string(&info).expect("序列化失败");

        // 反序列化
        let deserialized: UserCreate = serde_json::from_str(&serialized).expect("反序列化失败");

        // 验证
        assert_eq!(deserialized.username, "info_user");
        assert_eq!(deserialized.password, "password_def");
        assert_eq!(deserialized.nickname, Some("信息用户".to_string()));
    }

    #[test]
    fn test_user_view_hides_password_hash() {
        let user = User::create(UserCreate {
            username: "alice".to_string(),
            password: "secret".to_string(),
            nickname: Some("Alice".to_string()),
        });

        let view = UserView::from(&user);
        let json = serde_json::to_string(&view).expect("序列化失败");

        assert_eq!(
            view,
            UserView {
                username: "alice".to_string(),
                nickname: "Alice".to_string(),
            }
        );
        assert!(!json.contains("hashed_password"));
    }
}
