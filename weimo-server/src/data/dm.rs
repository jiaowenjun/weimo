use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;

use crate::data::{Db, MemoDb, UserDb};
use crate::data::{
    Memo, MemoCreate, MemoId, MemoSearchPage, MemoSearchQuery, MemoSearchRequest, MemoUpdate,
    Stats, User, UserCreate,
};
use crate::data::{TagTree, TreeMeta};
use crate::error::{WeimoError, WeimoResult};

#[derive(Debug)]
struct MemoManager {
    username: String,
    tag_tree: TagTree,
    max_id: MemoId,
}

impl MemoManager {
    pub fn new(username: &str) -> Self {
        Self {
            username: username.to_string(),
            tag_tree: TagTree::new(username),
            max_id: 0,
        }
    }

    pub async fn build<U: UserDb, M: MemoDb>(username: &str, db: &Db<U, M>) -> WeimoResult<Self> {
        let ids = db.get_memo_ids(username).await;
        tracing::info!("用户 {}: {} 条笔记", username, ids.len());

        let mut tag_tree = TagTree::new(username);
        tag_tree.build(db).await?;
        let max_id = *ids.iter().max().unwrap_or(&0);

        Ok(Self {
            username: username.to_string(),
            tag_tree,
            max_id,
        })
    }

    fn next_memo_id(&self) -> MemoId {
        self.max_id.saturating_add(1)
    }

    fn record_created(&mut self, memo: &Memo) {
        self.max_id = *memo.id();
        self.tag_tree.add_memo(memo.id(), memo.tags());
    }

    fn record_deleted(&mut self, memo: &Memo) {
        self.tag_tree.del_memo(memo.id(), memo.tags());
    }

    fn record_updated(&mut self, memo: &Memo) {
        self.tag_tree.upd_memo(memo.id(), memo.tags());
    }

    fn candidate_ids(&self, query: &MemoSearchQuery) -> WeimoResult<Option<Vec<MemoId>>> {
        let Some(tag) = query.tag.as_deref().filter(|tag| !tag.is_empty()) else {
            return Ok(None);
        };

        let ids = self
            .tag_tree
            .get_memo_ids(tag)?
            .into_iter()
            .copied()
            .collect::<Vec<_>>();
        Ok(Some(ids))
    }

    fn rename_tag(
        &mut self,
        old_tag: &str,
        new_tag: &str,
    ) -> WeimoResult<Vec<(MemoId, Vec<String>)>> {
        let affected_ids = self
            .tag_tree
            .get_memo_ids(old_tag)?
            .into_iter()
            .copied()
            .collect::<Vec<_>>();
        self.tag_tree.upd_tag(old_tag, new_tag)?;

        Ok(affected_ids
            .into_iter()
            .map(|id| {
                let tags = self
                    .tag_tree
                    .get_memo_tags(&id)
                    .into_iter()
                    .filter(|tag| !tag.is_empty())
                    .collect::<Vec<_>>();
                (id, tags)
            })
            .collect())
    }

    fn get_tags_meta(&self) -> TreeMeta {
        self.tag_tree.to_meta()
    }
}

#[derive(Debug, Clone)]
pub struct DataManager<U: UserDb, M: MemoDb> {
    db: Arc<RwLock<Db<U, M>>>,
    memo_managers: Arc<RwLock<HashMap<String, Arc<RwLock<MemoManager>>>>>,
}

impl<U: UserDb, M: MemoDb> DataManager<U, M> {
    pub async fn new(db: Db<U, M>) -> WeimoResult<Self> {
        let mut memo_managers = HashMap::new();
        for user in db.get_all_users().await {
            memo_managers.insert(
                user.clone(),
                Arc::new(RwLock::new(MemoManager::build(&user, &db).await?)),
            );
        }
        tracing::info!("已加载 {} 个用户", memo_managers.len());
        Ok(Self {
            db: Arc::new(RwLock::new(db)),
            memo_managers: Arc::new(RwLock::new(memo_managers)),
        })
    }

    async fn memo_manager(&self, username: &str) -> WeimoResult<Arc<RwLock<MemoManager>>> {
        self.memo_managers
            .read()
            .await
            .get(username)
            .cloned()
            .ok_or_else(|| WeimoError::UserNotFound(username.to_string()))
    }

    pub async fn create_user(&self, info: UserCreate) -> WeimoResult<User> {
        let user = {
            let mut db = self.db.write().await;
            db.create_user(info).await?
        };
        self.memo_managers.write().await.insert(
            user.username().to_string(),
            Arc::new(RwLock::new(MemoManager::new(user.username()))),
        );
        Ok(user)
    }

    pub async fn delete_user(&self, username: &str) -> WeimoResult<()> {
        {
            let mut db = self.db.write().await;
            db.delete_user(username).await?;
        }
        self.memo_managers.write().await.remove(username);
        Ok(())
    }

    pub async fn update_user_nickname(&self, username: &str, nickname: &str) -> WeimoResult<()> {
        self.db
            .write()
            .await
            .update_user_nickname(username, nickname)
            .await
    }

    pub async fn get_user(&self, username: &str) -> WeimoResult<User> {
        self.db.read().await.get_user(username).await
    }

    pub async fn user_exists(&self, username: &str) -> bool {
        self.db.read().await.user_exists(username).await
    }

    pub async fn create_memo(&self, username: &str, info: MemoCreate) -> WeimoResult<Memo> {
        let manager = self.memo_manager(username).await?;
        let mut manager = manager.write().await;
        let next_id = manager.next_memo_id();
        let memo = {
            let mut db = self.db.write().await;
            db.create_memo(&manager.username, info, next_id).await?
        };
        manager.record_created(&memo);
        Ok(memo)
    }

    pub async fn delete_memo(&self, username: &str, id: &MemoId) -> WeimoResult<Memo> {
        let manager = self.memo_manager(username).await?;
        let mut manager = manager.write().await;
        let memo = {
            let mut db = self.db.write().await;
            db.delete_memo(&manager.username, id).await?
        };
        manager.record_deleted(&memo);
        Ok(memo)
    }

    pub async fn update_memo(
        &self,
        username: &str,
        id: &MemoId,
        info: MemoUpdate,
    ) -> WeimoResult<Memo> {
        let manager = self.memo_manager(username).await?;
        let mut manager = manager.write().await;
        let memo = {
            let mut db = self.db.write().await;
            db.update_memo(&manager.username, id, info).await?
        };
        manager.record_updated(&memo);
        Ok(memo)
    }

    pub async fn get_memo(&self, username: &str, id: &MemoId) -> WeimoResult<Memo> {
        let manager = self.memo_manager(username).await?;
        let manager = manager.read().await;
        self.db.read().await.get_memo(&manager.username, id).await
    }

    pub async fn get_memos(&self, username: &str, ids: &[MemoId]) -> WeimoResult<Vec<Memo>> {
        let manager = self.memo_manager(username).await?;
        let manager = manager.read().await;
        self.db.read().await.get_memos(&manager.username, ids).await
    }

    pub async fn search_memo_page(
        &self,
        username: &str,
        request: &MemoSearchRequest,
    ) -> WeimoResult<MemoSearchPage> {
        let manager = self.memo_manager(username).await?;
        let candidates = {
            let manager = manager.read().await;
            manager.candidate_ids(&request.query)?
        };
        let db = self.db.read().await;
        let hits = db
            .search_memo_hits(username, &request.query, candidates.as_deref())
            .await?;
        let slice = request.paginate_hits(hits)?;
        let items = db.get_memos(username, &slice.ids).await?;

        Ok(MemoSearchPage {
            items,
            next_cursor: slice.next_cursor,
            has_more: slice.has_more,
            total_count: slice.total_count,
        })
    }

    pub async fn update_tag(
        &self,
        username: &str,
        old_tag: &str,
        new_tag: &str,
    ) -> WeimoResult<()> {
        let manager = self.memo_manager(username).await?;
        let mut manager = manager.write().await;
        let updates = manager.rename_tag(old_tag, new_tag)?;
        let mut db = self.db.write().await;
        for (id, tags) in updates {
            db.update_memo(
                &manager.username,
                &id,
                MemoUpdate {
                    tags: Some(tags),
                    content: None,
                },
            )
            .await?;
        }
        Ok(())
    }

    pub async fn get_stats(&self, username: &str) -> WeimoResult<Stats> {
        let manager = self.memo_manager(username).await?;
        let manager = manager.read().await;
        let db = self.db.read().await;
        Ok(Stats::build(&manager.username, &manager.tag_tree, &db).await)
    }

    pub async fn get_tags_meta(&self, username: &str) -> WeimoResult<TreeMeta> {
        let manager = self.memo_manager(username).await?;
        Ok(manager.read().await.get_tags_meta())
    }
}
