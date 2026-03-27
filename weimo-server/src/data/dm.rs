use std::collections::HashMap;

use crate::data::{Db, MemoDb, UserDb};
use crate::data::{Memo, MemoCreate, MemoId, MemoSearchQuery, MemoUpdate, Stats, User, UserCreate};
use crate::data::{TagTree, TreeMeta};
use crate::error::{WeimoError, WeimoResult};

#[derive(Debug)]
struct MemoManager {
    username: String,
    tag_tree: TagTree,
    stats: Stats,
    max_id: MemoId,
}

impl MemoManager {
    pub fn new(username: &str) -> Self {
        Self {
            username: username.to_string(),
            tag_tree: TagTree::new(username),
            stats: Stats::default(),
            max_id: 0,
        }
    }

    pub async fn build<U: UserDb, M: MemoDb>(username: &str, db: &Db<U, M>) -> WeimoResult<Self> {
        let ids = db.get_memo_ids(username).await;
        tracing::info!("用户 {}: {} 条笔记", username, ids.len());

        let mut tag_tree = TagTree::new(username);
        tag_tree.build(db).await?;
        let stats = Stats::build(username, &tag_tree, db).await;
        let max_id = *ids.iter().max().unwrap_or(&0);

        Ok(Self {
            username: username.to_string(),
            stats,
            tag_tree,
            max_id,
        })
    }

    pub async fn create_memo<U: UserDb, M: MemoDb>(
        &mut self,
        db: &mut Db<U, M>,
        info: MemoCreate,
    ) -> WeimoResult<Memo> {
        let tags = info.tags.clone();
        self.max_id += 1;
        let memo = db.create_memo(&self.username, info, self.max_id).await?;
        self.tag_tree.add_memo(memo.id(), &tags);
        self.stats = Stats::build(&self.username, &self.tag_tree, db).await;
        Ok(memo)
    }

    pub async fn delete_memo<U: UserDb, M: MemoDb>(
        &mut self,
        db: &mut Db<U, M>,
        id: &MemoId,
    ) -> WeimoResult<Memo> {
        let memo = db.delete_memo(&self.username, id).await?;
        self.tag_tree.del_memo(id, memo.tags());
        self.stats = Stats::build(&self.username, &self.tag_tree, db).await;
        Ok(memo)
    }

    pub async fn update_memo<U: UserDb, M: MemoDb>(
        &mut self,
        db: &mut Db<U, M>,
        id: &MemoId,
        info: MemoUpdate,
    ) -> WeimoResult<Memo> {
        if let Some(tags) = info.tags.clone() {
            self.tag_tree.upd_memo(id, &tags);
        }
        let memo = db.update_memo(&self.username, id, info).await?;
        self.stats = Stats::build(&self.username, &self.tag_tree, db).await;
        Ok(memo)
    }

    pub async fn get_memo<U: UserDb, M: MemoDb>(
        &self,
        db: &Db<U, M>,
        id: &MemoId,
    ) -> WeimoResult<Memo> {
        db.get_memo(&self.username, id).await
    }

    pub async fn get_memos<U: UserDb, M: MemoDb>(
        &self,
        db: &Db<U, M>,
        ids: &[MemoId],
    ) -> WeimoResult<Vec<Memo>> {
        db.get_memos(&self.username, ids).await
    }

    pub async fn search_memo_ids<U: UserDb, M: MemoDb>(
        &self,
        db: &Db<U, M>,
        query: &MemoSearchQuery,
    ) -> WeimoResult<Vec<MemoId>> {
        if let Some(tag) = query.tag.as_deref().filter(|tag| !tag.is_empty()) {
            let candidates = self
                .tag_tree
                .get_memo_ids(tag)?
                .into_iter()
                .copied()
                .collect::<Vec<_>>();

            return db
                .search_memo_ids(&self.username, query, Some(&candidates))
                .await;
        }

        db.search_memo_ids(&self.username, query, None).await
    }

    pub async fn search_memos<U: UserDb, M: MemoDb>(
        &self,
        db: &Db<U, M>,
        query: &MemoSearchQuery,
    ) -> WeimoResult<Vec<Memo>> {
        let ids = self.search_memo_ids(db, query).await?;
        db.get_memos(&self.username, &ids).await
    }

    pub async fn upd_tag<U: UserDb, M: MemoDb>(
        &mut self,
        db: &mut Db<U, M>,
        old_tag: &str,
        new_tag: &str,
    ) -> WeimoResult<()> {
        self.tag_tree.upd_tag_and_save(old_tag, new_tag, db).await?;
        self.stats = Stats::build(&self.username, &self.tag_tree, db).await;
        Ok(())
    }

    pub fn get_stats(&self) -> &Stats {
        &self.stats
    }

    pub fn get_tags_meta(&self) -> TreeMeta {
        self.tag_tree.to_meta()
    }
}

#[derive(Debug)]
pub struct DataManager<U: UserDb, M: MemoDb> {
    db: Db<U, M>,
    memo_managers: HashMap<String, MemoManager>,
}

impl<U: UserDb, M: MemoDb> DataManager<U, M> {
    pub async fn new(db: Db<U, M>) -> WeimoResult<Self> {
        let mut memo_managers = HashMap::new();
        for user in db.get_all_users().await {
            memo_managers.insert(user.clone(), MemoManager::build(&user, &db).await?);
        }
        tracing::info!("已加载 {} 个用户", memo_managers.len());
        Ok(Self { db, memo_managers })
    }

    pub async fn create_user(&mut self, info: UserCreate) -> WeimoResult<User> {
        let user = self.db.create_user(info).await?;
        self.memo_managers.insert(
            user.username().to_string(),
            MemoManager::new(user.username()),
        );
        Ok(user)
    }

    pub async fn delete_user(&mut self, username: &str) -> WeimoResult<()> {
        self.db.delete_user(username).await?;
        self.memo_managers.remove(username);
        Ok(())
    }

    pub async fn update_user_nickname(
        &mut self,
        username: &str,
        nickname: &str,
    ) -> WeimoResult<()> {
        self.db.update_user_nickname(username, nickname).await
    }

    pub async fn get_user(&self, username: &str) -> WeimoResult<User> {
        self.db.get_user(username).await
    }

    pub async fn user_exists(&self, username: &str) -> bool {
        self.db.user_exists(username).await
    }

    pub async fn create_memo(&mut self, username: &str, info: MemoCreate) -> WeimoResult<Memo> {
        self.memo_managers
            .get_mut(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .create_memo(&mut self.db, info)
            .await
    }

    pub async fn delete_memo(&mut self, username: &str, id: &MemoId) -> WeimoResult<Memo> {
        self.memo_managers
            .get_mut(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .delete_memo(&mut self.db, id)
            .await
    }

    pub async fn update_memo(
        &mut self,
        username: &str,
        id: &MemoId,
        info: MemoUpdate,
    ) -> WeimoResult<Memo> {
        self.memo_managers
            .get_mut(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .update_memo(&mut self.db, id, info)
            .await
    }

    pub async fn get_memo(&self, username: &str, id: &MemoId) -> WeimoResult<Memo> {
        self.memo_managers
            .get(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .get_memo(&self.db, id)
            .await
    }

    pub async fn get_memos(&self, username: &str, ids: &[MemoId]) -> WeimoResult<Vec<Memo>> {
        self.memo_managers
            .get(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .get_memos(&self.db, ids)
            .await
    }

    pub async fn search_memos(
        &self,
        username: &str,
        query: &MemoSearchQuery,
    ) -> WeimoResult<Vec<Memo>> {
        self.memo_managers
            .get(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .search_memos(&self.db, query)
            .await
    }

    pub async fn upd_tag(
        &mut self,
        username: &str,
        old_tag: &str,
        new_tag: &str,
    ) -> WeimoResult<()> {
        self.memo_managers
            .get_mut(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .upd_tag(&mut self.db, old_tag, new_tag)
            .await
    }

    pub fn get_stats(&self, username: &str) -> WeimoResult<Stats> {
        Ok(self
            .memo_managers
            .get(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .get_stats()
            .clone())
    }

    pub fn get_tags_meta(&self, username: &str) -> WeimoResult<TreeMeta> {
        Ok(self
            .memo_managers
            .get(username)
            .ok_or(WeimoError::UserNotFound(username.to_string()))?
            .get_tags_meta())
    }
}
