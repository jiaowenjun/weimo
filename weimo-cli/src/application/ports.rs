use std::sync::Mutex;

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::model::{
    Memo, MemoCreate, MemoId, MemoSearchQuery, Stats, Token, TreeMeta, User, UserCreate, UserLogin,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub version: u32,
    pub base_url: String,
    pub username: String,
    pub refresh_token: String,
}

#[async_trait]
pub trait ApiPort {
    fn base_url_string(&self) -> String;
    fn set_access_token(&mut self, token: Option<String>);
    fn set_refresh_token(&mut self, token: Option<String>);
    fn refresh_token(&self) -> Option<&str>;
    async fn login(&mut self, info: UserLogin) -> Result<Token>;
    async fn register(&mut self, info: UserCreate) -> Result<User>;
    async fn refresh(&mut self) -> Result<Token>;
    async fn get_me(&mut self) -> Result<User>;
    async fn get_stats(&mut self) -> Result<Stats>;
    async fn get_tag_meta(&mut self) -> Result<TreeMeta>;
    async fn get_memo_ids(&mut self, tag: Option<&str>) -> Result<Vec<MemoId>>;
    async fn search_memo_ids(&mut self, query: &MemoSearchQuery) -> Result<Vec<MemoId>>;
    async fn get_memo(&mut self, id: MemoId) -> Result<Memo>;
    async fn get_memos_batch(&mut self, ids: &[MemoId]) -> Result<Vec<Memo>>;
    async fn create_memo(&mut self, info: MemoCreate) -> Result<MemoId>;
    async fn update_memo(&mut self, id: MemoId, info: MemoCreate) -> Result<MemoId>;
    async fn delete_memo(&mut self, id: MemoId) -> Result<MemoId>;
}

#[async_trait]
pub trait SessionStore {
    async fn load(&self) -> Result<Option<Session>>;
    async fn save(&self, session: &Session) -> Result<()>;
    async fn clear(&self) -> Result<()>;
}

#[derive(Default)]
#[allow(dead_code)]
pub struct InMemorySessionStore {
    session: Mutex<Option<Session>>,
}

#[async_trait]
impl SessionStore for InMemorySessionStore {
    async fn load(&self) -> Result<Option<Session>> {
        Ok(self.session.lock().expect("session mutex poisoned").clone())
    }

    async fn save(&self, session: &Session) -> Result<()> {
        self.session
            .lock()
            .expect("session mutex poisoned")
            .replace(session.clone());
        Ok(())
    }

    async fn clear(&self) -> Result<()> {
        self.session.lock().expect("session mutex poisoned").take();
        Ok(())
    }
}
