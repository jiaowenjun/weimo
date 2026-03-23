use std::cell::RefCell;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::model::{
    Memo, MemoCreate, MemoId, Stats, Token, TreeMeta, User, UserCreate, UserLogin,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub version: u32,
    pub base_url: String,
    pub username: String,
    pub refresh_token: String,
}

pub trait ApiPort {
    fn base_url_string(&self) -> String;
    fn set_access_token(&mut self, token: Option<String>);
    fn access_token(&self) -> Option<&str>;
    fn set_refresh_token(&mut self, token: Option<String>);
    fn refresh_token(&self) -> Option<&str>;
    fn login(&mut self, info: UserLogin) -> Result<Token>;
    fn register(&mut self, info: UserCreate) -> Result<User>;
    fn refresh(&mut self) -> Result<Token>;
    fn get_me(&mut self) -> Result<User>;
    fn get_stats(&mut self) -> Result<Stats>;
    fn get_tag_meta(&mut self) -> Result<TreeMeta>;
    fn get_memo_ids(&mut self, tag: Option<&str>) -> Result<Vec<MemoId>>;
    fn get_memo(&mut self, id: MemoId) -> Result<Memo>;
    fn get_memos_batch(&mut self, ids: &[MemoId]) -> Result<Vec<Memo>>;
    fn create_memo(&mut self, info: MemoCreate) -> Result<MemoId>;
    fn update_memo(&mut self, id: MemoId, info: MemoCreate) -> Result<MemoId>;
    fn delete_memo(&mut self, id: MemoId) -> Result<MemoId>;
}

pub trait SessionStore {
    fn load(&self) -> Result<Option<Session>>;
    fn save(&self, session: &Session) -> Result<()>;
    fn clear(&self) -> Result<()>;
}

#[derive(Default)]
#[allow(dead_code)]
pub struct InMemorySessionStore {
    session: RefCell<Option<Session>>,
}

impl SessionStore for InMemorySessionStore {
    fn load(&self) -> Result<Option<Session>> {
        Ok(self.session.borrow().clone())
    }

    fn save(&self, session: &Session) -> Result<()> {
        self.session.replace(Some(session.clone()));
        Ok(())
    }

    fn clear(&self) -> Result<()> {
        self.session.replace(None);
        Ok(())
    }
}
