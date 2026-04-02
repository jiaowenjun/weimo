use std::sync::Arc;

use crate::config::ServerConfig;
use crate::data::{
    DataManager, Memo, MemoCreate, MemoDb, MemoId, MemoSearchPage, MemoSearchRequest, MemoUpdate,
    Stats, TreeMeta, User, UserCreate, UserDb,
};
use crate::error::WeimoResult;

#[derive(Debug, Clone)]
pub struct AppState<U: UserDb, M: MemoDb> {
    dm: DataManager<U, M>,
    config: Arc<ServerConfig>,
}

impl<U: UserDb, M: MemoDb> AppState<U, M> {
    pub fn new(data_manager: DataManager<U, M>, config: ServerConfig) -> Self {
        Self {
            dm: data_manager,
            config: Arc::new(config),
        }
    }

    pub fn config(&self) -> &ServerConfig {
        self.config.as_ref()
    }

    pub async fn get_user(&self, username: &str) -> WeimoResult<User> {
        self.dm.get_user(username).await
    }

    pub async fn create_user(&self, info: UserCreate) -> WeimoResult<User> {
        self.dm.create_user(info).await
    }

    pub async fn delete_user(&self, username: &str) -> WeimoResult<()> {
        self.dm.delete_user(username).await
    }

    pub async fn update_user_nickname(&self, username: &str, nickname: &str) -> WeimoResult<()> {
        self.dm.update_user_nickname(username, nickname).await
    }

    pub async fn user_exists(&self, username: &str) -> bool {
        self.dm.user_exists(username).await
    }

    pub async fn get_stats(&self, username: &str) -> WeimoResult<Stats> {
        self.dm.get_stats(username).await
    }

    pub async fn search_memo_page(
        &self,
        username: &str,
        request: &MemoSearchRequest,
    ) -> WeimoResult<MemoSearchPage> {
        self.dm.search_memo_page(username, request).await
    }

    pub async fn get_memo(&self, username: &str, id: &MemoId) -> WeimoResult<Memo> {
        self.dm.get_memo(username, id).await
    }

    pub async fn get_memos(&self, username: &str, ids: &[MemoId]) -> WeimoResult<Vec<Memo>> {
        self.dm.get_memos(username, ids).await
    }

    pub async fn create_memo(&self, username: &str, info: MemoCreate) -> WeimoResult<Memo> {
        self.dm.create_memo(username, info).await
    }

    pub async fn update_memo(
        &self,
        username: &str,
        id: &MemoId,
        info: MemoUpdate,
    ) -> WeimoResult<Memo> {
        self.dm.update_memo(username, id, info).await
    }

    pub async fn delete_memo(&self, username: &str, id: &MemoId) -> WeimoResult<Memo> {
        self.dm.delete_memo(username, id).await
    }

    pub async fn get_tags_meta(&self, username: &str) -> WeimoResult<TreeMeta> {
        self.dm.get_tags_meta(username).await
    }

    pub async fn update_tag(
        &self,
        username: &str,
        old_tag: &str,
        new_tag: &str,
    ) -> WeimoResult<()> {
        self.dm.update_tag(username, old_tag, new_tag).await
    }
}
