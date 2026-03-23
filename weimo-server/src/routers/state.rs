use std::sync::Arc;
use tokio::sync::Mutex;

use crate::data::{
    DataManager, Memo, MemoCreate, MemoDb, MemoId, MemoUpdate, Stats, TreeMeta, User, UserCreate,
    UserDb,
};
use crate::error::WeimoResult;

#[derive(Debug, Clone)]
pub struct AppState<U: UserDb, M: MemoDb> {
    pub dm: Arc<Mutex<DataManager<U, M>>>,
}

impl<U: UserDb, M: MemoDb> AppState<U, M> {
    pub fn new(data_manager: DataManager<U, M>) -> Self {
        Self {
            dm: Arc::new(Mutex::new(data_manager)),
        }
    }

    pub async fn get_user(&self, username: &str) -> WeimoResult<User> {
        self.dm.lock().await.get_user(username).await
    }

    pub async fn create_user(&self, info: UserCreate) -> WeimoResult<User> {
        self.dm.lock().await.create_user(info).await
    }

    pub async fn delete_user(&self, username: &str) -> WeimoResult<()> {
        self.dm.lock().await.delete_user(username).await
    }

    pub async fn update_user_nickname(&self, username: &str, nickname: &str) -> WeimoResult<()> {
        self.dm
            .lock()
            .await
            .update_user_nickname(username, nickname)
            .await
    }

    pub async fn user_exists(&self, username: &str) -> bool {
        self.dm.lock().await.user_exists(username).await
    }

    pub async fn get_stats(&self, username: &str) -> WeimoResult<Stats> {
        self.dm.lock().await.get_stats(username)
    }

    pub async fn get_memo_ids(&self, username: &str, tag: &str) -> WeimoResult<Vec<MemoId>> {
        self.dm
            .lock()
            .await
            .get_memo_ids(username, tag)
            .map(|ids| ids.iter().map(|&id| *id).collect())
    }

    pub async fn get_memo(&self, username: &str, id: &MemoId) -> WeimoResult<Memo> {
        self.dm.lock().await.get_memo(username, id).await
    }

    pub async fn get_memos(&self, username: &str, ids: &[MemoId]) -> WeimoResult<Vec<Memo>> {
        self.dm.lock().await.get_memos(username, ids).await
    }

    pub async fn create_memo(&self, username: &str, info: MemoCreate) -> WeimoResult<Memo> {
        self.dm.lock().await.create_memo(username, info).await
    }

    pub async fn update_memo(
        &self,
        username: &str,
        id: &MemoId,
        info: MemoUpdate,
    ) -> WeimoResult<Memo> {
        self.dm.lock().await.update_memo(username, id, info).await
    }

    pub async fn delete_memo(&self, username: &str, id: &MemoId) -> WeimoResult<Memo> {
        self.dm.lock().await.delete_memo(username, id).await
    }

    pub async fn get_tags_meta(&self, username: &str) -> WeimoResult<TreeMeta> {
        self.dm.lock().await.get_tags_meta(username)
    }

    pub async fn update_tag(
        &self,
        username: &str,
        old_tag: &str,
        new_tag: &str,
    ) -> WeimoResult<()> {
        self.dm
            .lock()
            .await
            .upd_tag(username, old_tag, new_tag)
            .await
    }
}
