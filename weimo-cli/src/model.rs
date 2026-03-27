use serde::{Deserialize, Serialize};

pub type MemoId = i64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub token: String,
    pub token_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLogin {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreate {
    pub username: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub nickname: String,
}

pub type MemoUtcArray = [i32; 9];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoDto {
    pub id: MemoId,
    pub ct_utc: MemoUtcArray,
    pub mt_utc: MemoUtcArray,
    pub tags: Vec<String>,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct Memo {
    pub id: MemoId,
    pub ct: String,
    pub mt: String,
    pub tags: Vec<String>,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoCreate {
    pub content: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct MemoSearchQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<MemoTextFilter>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct MemoTextFilter {
    pub contains: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemoSearchPageDto {
    pub items: Vec<MemoDto>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
    pub total_count: usize,
}

#[derive(Debug, Clone, Default)]
pub struct MemoSearchPage {
    pub items: Vec<Memo>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
    pub total_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeMeta {
    pub label: String,
    pub tag: String,
    pub item_count: usize,
    pub children: Vec<TreeMeta>,
}
