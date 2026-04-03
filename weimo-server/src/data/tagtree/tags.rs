use crate::data::{Db, MemoDb, MemoId, TreeMeta, UserDb};
use crate::error::WeimoResult;
use crate::treebag::Tree;

#[cfg(test)]
use crate::data::MemoUpdate;
#[cfg(test)]
use std::collections::HashMap;

type TreeType = Tree<MemoId>;

/// 标签树
#[derive(Debug)]
pub struct TagTree {
    /// 用户
    username: String,
    /// 树实现
    tree: TreeType,
}

impl TagTree {
    /// 创建新的标签树
    pub fn new(username: &str) -> Self {
        Self {
            username: username.to_string(),
            tree: TreeType::new(""),
        }
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    /// 将笔记添加到其所有标签对应的节点
    /// 若标签列表为空，添加到根节点
    pub fn add_memo(&mut self, id: &MemoId, tags: &[String]) {
        if tags.is_empty() {
            self.tree.add_item(id, &[String::new()]);
        } else {
            self.tree.add_item(id, tags);
        }
    }

    /// 从所有相关标签节点中移除笔记
    /// 若标签列表为空，从根节点移除
    pub fn del_memo(&mut self, id: &MemoId, tags: &[String]) {
        if tags.is_empty() {
            self.tree.delete_item(id, &[String::new()]);
        } else {
            self.tree.delete_item(id, tags);
        }
    }

    /// 更新笔记的标签
    /// 若新标签列表为空，将笔记移动到根节点
    pub fn upd_memo(&mut self, id: &MemoId, new_tags: &[String]) {
        // 获取旧标签
        let old_tags = self.get_memo_tags(id);

        // 处理空标签情况
        let new_tags_to_use = if new_tags.is_empty() {
            vec![String::new()]
        } else {
            new_tags.to_vec()
        };

        // 如果标签没有变化，直接返回
        if old_tags.len() == new_tags_to_use.len()
            && old_tags.iter().all(|t| new_tags_to_use.contains(t))
        {
            return;
        }

        self.tree.move_item(id, &old_tags, &new_tags_to_use);
    }

    /// 更新标签
    pub fn upd_tag(&mut self, tag: &str, new_tag: &str) -> WeimoResult<()> {
        self.tree.move_path(tag, new_tag)?;
        Ok(())
    }

    /// 列出所有标签
    pub fn get_tags(&self) -> Vec<String> {
        self.tree.list_paths()
    }

    /// 列出该标签及其所有子标签下的笔记ID
    pub fn get_memo_ids(&self, tag: &str) -> WeimoResult<Vec<&MemoId>> {
        let mut ids: Vec<&MemoId> = self.tree.get_items(tag)?.into_iter().collect();
        ids.sort_unstable_by(|a, b| b.cmp(a));
        Ok(ids)
    }

    /// 获取笔记的标签
    pub fn get_memo_tags(&self, id: &MemoId) -> Vec<String> {
        self.tree.get_item_paths(id)
    }

    pub fn to_meta(&self) -> TreeMeta {
        self.tree.view().into()
    }

    pub async fn build<U: UserDb, M: MemoDb>(&mut self, driver: &Db<U, M>) -> WeimoResult<()> {
        let ids = driver.get_memo_ids(self.username()).await;
        for id in ids {
            let memo = driver.get_memo(self.username(), &id).await?;
            self.add_memo(&id, memo.tags());
        }
        Ok(())
    }

    #[cfg(test)]
    pub async fn save<U: UserDb, M: MemoDb>(&mut self, driver: &mut Db<U, M>) -> WeimoResult<()> {
        let mut tags_by_id: HashMap<&MemoId, Vec<String>> = HashMap::new();
        for path in self.tree.list_paths() {
            let ids = self.tree.get_bag(&path)?;
            for id in ids {
                tags_by_id.entry(id).or_default().push(path.clone());
            }
        }
        for (id, tags) in tags_by_id {
            driver
                .update_memo(
                    self.username(),
                    id,
                    MemoUpdate {
                        tags: Some(tags),
                        content: None,
                    },
                )
                .await?;
        }
        Ok(())
    }

    #[cfg(test)]
    pub async fn upd_tag_and_save<U: UserDb, M: MemoDb>(
        &mut self,
        tag: &str,
        new_tag: &str,
        driver: &mut Db<U, M>,
    ) -> WeimoResult<()> {
        self.upd_tag(tag, new_tag)?;
        self.save(driver).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::MdDb;
    use crate::data::{MemoCreate, UserCreate};
    use std::sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    };
    use tempfile::tempdir;
    use tokio::sync::Mutex;

    #[test]
    fn test_new_tag_tree() {
        let tag_tree = TagTree::new("user1");
        assert_eq!(tag_tree.username(), "user1");
        assert_eq!(tag_tree.get_tags().len(), 0);
    }

    #[test]
    fn test_add_memo() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加带标签的笔记
        tag_tree.add_memo(&memo_id, &["tag1".to_string(), "tag2".to_string()]);

        // 验证标签和笔记关联
        assert_eq!(tag_tree.get_tags().len(), 2);
        assert!(tag_tree.get_tags().contains(&"tag1".to_string()));
        assert!(tag_tree.get_tags().contains(&"tag2".to_string()));

        let memo_tags = tag_tree.get_memo_tags(&memo_id);
        assert_eq!(memo_tags.len(), 2);
        assert!(memo_tags.contains(&"tag1".to_string()));
        assert!(memo_tags.contains(&"tag2".to_string()));
    }

    #[test]
    fn test_add_memo_no_tags() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加无标签笔记
        tag_tree.add_memo(&memo_id, &[]);

        // 验证笔记被添加到根节点下的空字符串路径
        let memo_ids = tag_tree.get_memo_ids("").unwrap();
        assert!(memo_ids.contains(&&memo_id));

        // 验证笔记没有关联标签
        let memo_tags = tag_tree.get_memo_tags(&memo_id);
        assert_eq!(memo_tags, vec!["".to_string()]);
    }

    #[test]
    fn test_del_memo() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加笔记
        tag_tree.add_memo(&memo_id, &["tag1".to_string(), "tag2".to_string()]);

        // 删除指定标签下的笔记
        tag_tree.del_memo(&memo_id, &["tag1".to_string()]);

        // 验证结果
        let memo_tags = tag_tree.get_memo_tags(&memo_id);
        assert_eq!(memo_tags.len(), 1);
        assert!(memo_tags.contains(&"tag2".to_string()));
        assert!(!memo_tags.contains(&"tag1".to_string()));
    }

    #[test]
    fn test_upd_memo() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加笔记
        tag_tree.add_memo(&memo_id, &["old_tag1".to_string(), "old_tag2".to_string()]);

        // 更新笔记标签
        tag_tree.upd_memo(&memo_id, &["new_tag1".to_string(), "old_tag2".to_string()]);

        // 验证结果
        let memo_tags = tag_tree.get_memo_tags(&memo_id);
        assert_eq!(memo_tags.len(), 2);
        assert!(memo_tags.contains(&"new_tag1".to_string()));
        assert!(memo_tags.contains(&"old_tag2".to_string()));
        assert!(!memo_tags.contains(&"old_tag1".to_string()));
    }

    #[test]
    fn test_upd_tag() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加笔记
        tag_tree.add_memo(&memo_id, &["old_tag".to_string()]);

        // 更新标签
        let result = tag_tree.upd_tag("old_tag", "new_tag");
        assert!(result.is_ok());

        // 验证结果
        let memo_tags = tag_tree.get_memo_tags(&memo_id);
        assert_eq!(memo_tags.len(), 1);
        assert!(memo_tags.contains(&"new_tag".to_string()));
        assert!(!memo_tags.contains(&"old_tag".to_string()));
    }

    #[test]
    fn test_get_tags() {
        let mut tag_tree = TagTree::new("user1");
        let id1: MemoId = 1;
        let id2: MemoId = 2;
        let id3: MemoId = 3;

        // 添加带不同标签的笔记
        tag_tree.add_memo(&id1, &["tag1".to_string()]);
        tag_tree.add_memo(&id2, &["tag2".to_string()]);
        tag_tree.add_memo(&id3, &["tag1/subtag".to_string()]);

        // 获取所有标签
        let tags = tag_tree.get_tags();

        // 验证结果
        assert_eq!(tags.len(), 3);
        assert!(tags.contains(&"tag1".to_string()));
        assert!(tags.contains(&"tag2".to_string()));
        assert!(tags.contains(&"tag1/subtag".to_string()));
    }

    #[test]
    fn test_get_memo_ids() {
        let mut tag_tree = TagTree::new("user1");
        let id1: MemoId = 1;
        let id2: MemoId = 2;
        let id3: MemoId = 3;

        // 添加笔记到不同标签
        tag_tree.add_memo(&id1, &["parent".to_string()]);
        tag_tree.add_memo(&id2, &["parent/child1".to_string()]);
        tag_tree.add_memo(&id3, &["parent/child2".to_string()]);

        // 获取parent标签下的所有笔记 - 应该包含所有子标签下的笔记
        let parent_memos = tag_tree.get_memo_ids("parent").unwrap();
        let parent_memos: Vec<MemoId> = parent_memos.into_iter().copied().collect();
        assert_eq!(parent_memos, vec![id3, id2, id1]);

        // 获取子标签下的笔记
        let child1_memos = tag_tree.get_memo_ids("parent/child1").unwrap();
        assert!(child1_memos.contains(&&id2));

        let child2_memos = tag_tree.get_memo_ids("parent/child2").unwrap();
        assert!(child2_memos.contains(&&id3));
    }

    #[test]
    fn test_get_memo_tags() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加笔记到多个标签
        tag_tree.add_memo(
            &memo_id,
            &[
                "tag1".to_string(),
                "tag2".to_string(),
                "tag3/subtag".to_string(),
            ],
        );

        // 获取笔记的标签
        let tags = tag_tree.get_memo_tags(&memo_id);

        // 验证结果
        assert_eq!(tags.len(), 3);
        assert!(tags.contains(&"tag1".to_string()));
        assert!(tags.contains(&"tag2".to_string()));
        assert!(tags.contains(&"tag3/subtag".to_string()));
    }

    #[test]
    fn test_upd_memo_no_change() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加笔记到标签
        tag_tree.add_memo(&memo_id, &["tag1".to_string(), "tag2".to_string()]);

        // 更新为相同的标签
        tag_tree.upd_memo(&memo_id, &["tag1".to_string(), "tag2".to_string()]);

        // 验证标签没有变化
        let memo_tags = tag_tree.get_memo_tags(&memo_id);
        assert_eq!(memo_tags.len(), 2);
        assert!(memo_tags.contains(&"tag1".to_string()));
        assert!(memo_tags.contains(&"tag2".to_string()));
    }

    #[test]
    fn test_upd_memo_to_no_tags() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加笔记到标签
        tag_tree.add_memo(&memo_id, &["tag1".to_string(), "tag2".to_string()]);

        // 更新为无标签
        tag_tree.upd_memo(&memo_id, &[]);

        // 验证笔记被移动到根节点下的空字符串路径
        let memo_ids = tag_tree.get_memo_ids("").unwrap();
        assert!(memo_ids.contains(&&memo_id));

        // 获取笔记标签
        let memo_tags = tag_tree.get_memo_tags(&memo_id);
        assert_eq!(memo_tags, vec!["".to_string()]);
    }

    #[test]
    fn test_upd_tag_nonexistent() {
        let mut tag_tree = TagTree::new("user1");

        // 尝试更新不存在的标签
        let result = tag_tree.upd_tag("nonexistent_tag", "new_tag");
        assert!(result.is_err());
    }

    #[test]
    fn test_complex_tag_hierarchy() {
        let mut tag_tree = TagTree::new("user1");
        let id1: MemoId = 1;
        let id2: MemoId = 2;
        let id3: MemoId = 3;
        let id4: MemoId = 4;

        // 创建复杂的标签层级结构
        tag_tree.add_memo(&id1, &["a".to_string()]);
        tag_tree.add_memo(&id2, &["a/b".to_string()]);
        tag_tree.add_memo(&id3, &["a/b/c".to_string()]);
        tag_tree.add_memo(&id4, &["a/b/c/d".to_string()]);

        // 测试获取 a 标签下的笔记 - 应该包含所有子标签下的笔记
        let a_memos = tag_tree.get_memo_ids("a").unwrap();
        assert!(a_memos.contains(&&id1));

        // 测试获取 a/b 标签下的笔记
        let ab_memos = tag_tree.get_memo_ids("a/b").unwrap();
        assert!(ab_memos.contains(&&id2));

        // 测试获取 a/b/c 标签下的笔记
        let abc_memos = tag_tree.get_memo_ids("a/b/c").unwrap();
        assert!(abc_memos.contains(&&id3));

        // 测试更新标签后的层级结构
        tag_tree.upd_tag("a/b", "a/new_b").unwrap();

        // 验证更新后的标签结构
        let anewb_memos = tag_tree.get_memo_ids("a/new_b").unwrap();
        assert!(anewb_memos.contains(&&id2));
    }

    #[test]
    fn test_multiple_tag_deletion() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 添加笔记到多个标签
        tag_tree.add_memo(
            &memo_id,
            &["tag1".to_string(), "tag2".to_string(), "tag3".to_string()],
        );

        // 验证笔记存在于所有标签
        let tag1_memos = tag_tree.get_memo_ids("tag1");
        assert!(tag1_memos.is_ok());
        assert!(tag1_memos.unwrap().contains(&&memo_id));

        let tag2_memos = tag_tree.get_memo_ids("tag2");
        assert!(tag2_memos.is_ok());
        assert!(tag2_memos.unwrap().contains(&&memo_id));

        let tag3_memos = tag_tree.get_memo_ids("tag3");
        assert!(tag3_memos.is_ok());
        assert!(tag3_memos.unwrap().contains(&&memo_id));

        // 同时从多个标签中删除笔记
        tag_tree.del_memo(&memo_id, &["tag1".to_string(), "tag3".to_string()]);

        // 验证删除结果 - 标签1和标签3下不再有该笔记
        if let Ok(tag1_memos) = tag_tree.get_memo_ids("tag1") {
            assert!(!tag1_memos.contains(&&memo_id));
        }

        // 标签2下仍有该笔记
        let tag2_memos = tag_tree.get_memo_ids("tag2");
        assert!(tag2_memos.is_ok());
        assert!(tag2_memos.unwrap().contains(&&memo_id));

        // 标签3下不再有该笔记
        if let Ok(tag3_memos) = tag_tree.get_memo_ids("tag3") {
            assert!(!tag3_memos.contains(&&memo_id));
        }
    }

    #[test]
    fn test_add_same_memo_multiple_times() {
        let mut tag_tree = TagTree::new("user1");
        let memo_id: MemoId = 1;

        // 多次添加同一个笔记到同一个标签
        tag_tree.add_memo(&memo_id, &["tag1".to_string()]);
        tag_tree.add_memo(&memo_id, &["tag1".to_string()]);

        // 验证笔记只被添加一次
        assert_eq!(tag_tree.get_memo_ids("tag1").unwrap().len(), 1);
        assert_eq!(tag_tree.get_memo_tags(&memo_id).len(), 1);
    }

    /// 创建测试数据库和用户
    async fn setup_test_db() -> (MdDb, String, tempfile::TempDir) {
        // 创建临时目录
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().to_str().unwrap().to_string();

        // 创建MdDb实例
        let mut db = MdDb::new(&db_path).await;

        // 创建用户
        let user_name = "test_user".to_string();
        let user_info = UserCreate {
            username: user_name.clone(),
            password: "test_password_hash".to_string(),
            nickname: Some("测试用户".to_string()),
        };
        db.create_user(user_info).await.unwrap();

        (db, user_name, temp_dir)
    }

    /// 创建测试标签树并从数据库构建
    async fn setup_tag_tree(db: &mut MdDb, user_name: &str) -> TagTree {
        let mut tag_tree = TagTree::new(user_name);
        tag_tree.build(db).await.unwrap();
        tag_tree
    }

    /// 创建测试笔记
    async fn create_test_memo(
        db: &mut MdDb,
        user_name: &str,
        content: &str,
        tags: Vec<String>,
    ) -> MemoId {
        // 使用静态原子变量确保每次生成的ID都是唯一的
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst) as MemoId;

        let memo = MemoCreate {
            content: content.to_string(),
            tags,
        };
        *db.create_memo(user_name, memo, id).await.unwrap().id()
    }

    #[tokio::test]
    async fn test_build_async() {
        // 使用辅助函数创建测试环境
        let (mut db, user_name, _temp_dir) = setup_test_db().await;

        // 创建几个带标签的笔记，使用不同的ID
        let memo_id1 = create_test_memo(
            &mut db,
            &user_name,
            "测试内容1",
            vec!["标签1".to_string(), "标签2".to_string()],
        )
        .await;

        let memo_id2 = create_test_memo(
            &mut db,
            &user_name,
            "测试内容2",
            vec!["标签2".to_string(), "标签3".to_string()],
        )
        .await;

        // 验证笔记已正确创建，并且有不同的ID
        assert_ne!(memo_id1, memo_id2, "笔记ID应该不同");

        let memo1 = db.get_memo(&user_name, &memo_id1).await.unwrap();
        let memo2 = db.get_memo(&user_name, &memo_id2).await.unwrap();

        println!("Memo 1 (ID: {}) tags: {:?}", memo_id1, memo1.tags());
        println!("Memo 2 (ID: {}) tags: {:?}", memo_id2, memo2.tags());

        // 获取所有笔记ID
        let ids = db.get_memo_ids(&user_name).await;
        println!("All memo IDs: {:?}", ids);
        assert_eq!(ids.len(), 2, "应该有两个笔记");

        // 创建标签树并构建
        let mut tag_tree = TagTree::new(&user_name);
        tag_tree.build(&db).await.unwrap();

        // 打印标签树中的所有标签
        let tags = tag_tree.get_tags();
        println!("Tags in tree: {:?}", tags);

        // 验证标签树中是否包含所有标签
        assert!(
            tags.contains(&"标签1".to_string()),
            "标签1 not found in tags"
        );
        assert!(
            tags.contains(&"标签2".to_string()),
            "标签2 not found in tags"
        );
        assert!(
            tags.contains(&"标签3".to_string()),
            "标签3 not found in tags"
        );

        // 验证标签下的笔记ID
        let memo_ids1 = tag_tree.get_memo_ids("标签1").unwrap();
        println!("Memos under 标签1: {:?}", memo_ids1);
        assert!(memo_ids1.contains(&&memo_id1));

        let memo_ids2 = tag_tree.get_memo_ids("标签2").unwrap();
        println!("Memos under 标签2: {:?}", memo_ids2);
        assert!(memo_ids2.contains(&&memo_id1));
        assert!(memo_ids2.contains(&&memo_id2));

        let memo_ids3 = tag_tree.get_memo_ids("标签3").unwrap();
        println!("Memos under 标签3: {:?}", memo_ids3);
        assert!(memo_ids3.contains(&&memo_id2));
    }

    #[tokio::test]
    async fn test_save_async() {
        // 使用辅助函数创建测试环境
        let (mut db, user_name, _temp_dir) = setup_test_db().await;

        // 创建笔记并添加到数据库
        let memo_id =
            create_test_memo(&mut db, &user_name, "测试内容", vec!["旧标签".to_string()]).await;

        // 创建标签树并构建
        let mut tag_tree = setup_tag_tree(&mut db, &user_name).await;

        // 修改标签树中的标签
        tag_tree.upd_memo(&memo_id, &["新标签1".to_string(), "新标签2".to_string()]);

        // 同步回数据库
        tag_tree.save(&mut db).await.unwrap();

        // 从数据库获取笔记，验证标签已更新
        let updated_memo = db.get_memo(&user_name, &memo_id).await.unwrap();
        let updated_tags = updated_memo.tags();

        assert_eq!(updated_tags.len(), 2);
        assert!(updated_tags.contains(&"新标签1".to_string()));
        assert!(updated_tags.contains(&"新标签2".to_string()));
        assert!(!updated_tags.contains(&"旧标签".to_string()));
    }

    #[tokio::test]
    async fn test_upd_tag_and_save_async() {
        // 创建临时目录
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().to_str().unwrap();

        // 创建MdDb实例
        let mut db = MdDb::new(db_path.to_string()).await;

        // 创建用户
        let user_info = UserCreate {
            username: "test_user".to_string(),
            password: "test_password_hash".to_string(),
            nickname: Some("测试用户".to_string()),
        };
        db.create_user(user_info).await.unwrap();

        // 创建笔记并添加到数据库
        let memo1 = MemoCreate {
            content: "内容1".to_string(),
            tags: vec!["分类/子分类".to_string()],
        };
        let memo2 = MemoCreate {
            content: "内容2".to_string(),
            tags: vec!["分类/子分类".to_string(), "其他标签".to_string()],
        };

        let memo_id1 = *db.create_memo("test_user", memo1, 123).await.unwrap().id();
        let memo_id2 = *db.create_memo("test_user", memo2, 123).await.unwrap().id();

        // 创建标签树并构建
        let mut tag_tree = TagTree::new("test_user");
        tag_tree.build(&db).await.unwrap();

        // 测试标签更新和同步
        tag_tree
            .upd_tag_and_save("分类/子分类", "新分类/新子分类", &mut db)
            .await
            .unwrap();

        // 验证标签树中的标签已更新
        let tags = tag_tree.get_tags();
        assert!(tags.contains(&"新分类/新子分类".to_string()));
        assert!(!tags.contains(&"分类/子分类".to_string()));

        // 验证数据库中的笔记标签也已更新
        let updated_memo1 = db.get_memo("test_user", &memo_id1).await.unwrap();
        let updated_tags1 = updated_memo1.tags();
        assert!(updated_tags1.contains(&"新分类/新子分类".to_string()));
        assert!(!updated_tags1.contains(&"分类/子分类".to_string()));

        let updated_memo2 = db.get_memo("test_user", &memo_id2).await.unwrap();
        let updated_tags2 = updated_memo2.tags();
        assert!(updated_tags2.contains(&"新分类/新子分类".to_string()));
        assert!(updated_tags2.contains(&"其他标签".to_string()));
        assert!(!updated_tags2.contains(&"分类/子分类".to_string()));
    }

    #[tokio::test]
    async fn test_empty_tags_handling() {
        // 创建临时目录
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().to_str().unwrap();

        // 创建MdDb实例
        let mut db = MdDb::new(db_path.to_string()).await;

        // 创建用户
        let user_info = UserCreate {
            username: "test_user".to_string(),
            password: "test_password_hash".to_string(),
            nickname: Some("测试用户".to_string()),
        };
        db.create_user(user_info).await.unwrap();

        // 创建笔记，不带标签
        let memo = MemoCreate {
            content: "无标签内容".to_string(),
            tags: vec![],
        };
        let memo_id = *db.create_memo("test_user", memo, 1).await.unwrap().id();

        // 创建标签树并构建
        let mut tag_tree = TagTree::new("test_user");
        tag_tree.build(&db).await.unwrap();

        // 验证空标签处理
        let memo_tags = tag_tree.get_memo_tags(&memo_id);
        assert_eq!(memo_tags, vec!["".to_string()]);

        // 添加标签
        tag_tree.upd_memo(&memo_id, &["新标签".to_string()]);
        tag_tree.save(&mut db).await.unwrap();

        // 验证标签已添加
        let updated_memo = db.get_memo("test_user", &memo_id).await.unwrap();
        let updated_tags = updated_memo.tags();
        assert_eq!(updated_tags.len(), 1);
        assert!(updated_tags.contains(&"新标签".to_string()));

        // 再次清空标签
        tag_tree.upd_memo(&memo_id, &[]);
        tag_tree.save(&mut db).await.unwrap();

        // 验证标签已清空
        let updated_memo = db.get_memo("test_user", &memo_id).await.unwrap();
        let updated_tags = updated_memo.tags();
        assert_eq!(updated_tags.len(), 1);
        assert!(updated_tags.contains(&"".to_string()));
    }

    #[tokio::test]
    async fn test_upd_tag_failure() {
        // 创建临时目录
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().to_str().unwrap();

        // 创建MdDb实例
        let mut db = MdDb::new(db_path.to_string()).await;

        // 创建用户
        let user_info = UserCreate {
            username: "test_user".to_string(),
            password: "test_password_hash".to_string(),
            nickname: Some("测试用户".to_string()),
        };
        db.create_user(user_info).await.unwrap();

        // 创建笔记
        let memo = MemoCreate {
            content: "测试内容".to_string(),
            tags: vec!["标签1".to_string()],
        };
        let memo_id = *db.create_memo("test_user", memo, 1).await.unwrap().id();

        // 创建标签树并构建
        let mut tag_tree = TagTree::new("test_user");
        tag_tree.build(&db).await.unwrap();

        // 尝试更新不存在的标签
        let result = tag_tree
            .upd_tag_and_save("不存在的标签", "新标签", &mut db)
            .await;
        assert!(result.is_err());

        // 验证原标签仍然存在
        let memo = db.get_memo("test_user", &memo_id).await.unwrap();
        let tags = memo.tags();
        assert_eq!(tags.len(), 1);
        assert!(tags.contains(&"标签1".to_string()));
    }

    #[tokio::test]
    async fn test_concurrent_tag_operations() {
        // 创建临时目录
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().to_str().unwrap();

        // 创建MdDb实例
        let db = Arc::new(Mutex::new(MdDb::new(db_path.to_string()).await));

        // 创建用户
        let user_info = UserCreate {
            username: "test_user".to_string(),
            password: "test_password_hash".to_string(),
            nickname: Some("测试用户".to_string()),
        };
        db.lock().await.create_user(user_info).await.unwrap();

        // 创建初始笔记
        let memo = MemoCreate {
            content: "测试内容".to_string(),
            tags: vec![
                "标签1".to_string(),
                "标签2".to_string(),
                "标签3".to_string(),
            ],
        };
        let memo_id = *db
            .lock()
            .await
            .create_memo("test_user", memo, 1)
            .await
            .unwrap()
            .id();

        // 创建共享的标签树
        let tag_tree = Arc::new(Mutex::new(TagTree::new("test_user")));
        tag_tree
            .lock()
            .await
            .build(&*db.lock().await)
            .await
            .unwrap();

        // 创建多个并发任务
        let mut tasks = Vec::new();

        // 任务1: 更新标签1到新标签1
        let tag_tree_clone = Arc::clone(&tag_tree);
        let db_clone = Arc::clone(&db);
        let task1 = tokio::spawn(async move {
            let mut tag_tree = tag_tree_clone.lock().await;
            let mut db = db_clone.lock().await;
            tag_tree
                .upd_tag_and_save("标签1", "新标签1", &mut *db)
                .await
        });
        tasks.push(task1);

        // 任务2: 更新标签2到新标签2
        let tag_tree_clone = Arc::clone(&tag_tree);
        let db_clone = Arc::clone(&db);
        let task2 = tokio::spawn(async move {
            let mut tag_tree = tag_tree_clone.lock().await;
            let mut db = db_clone.lock().await;
            tag_tree
                .upd_tag_and_save("标签2", "新标签2", &mut *db)
                .await
        });
        tasks.push(task2);

        // 任务3: 更新标签3到新标签3
        let tag_tree_clone = Arc::clone(&tag_tree);
        let db_clone = Arc::clone(&db);
        let task3 = tokio::spawn(async move {
            let mut tag_tree = tag_tree_clone.lock().await;
            let mut db = db_clone.lock().await;
            tag_tree
                .upd_tag_and_save("标签3", "新标签3", &mut *db)
                .await
        });
        tasks.push(task3);

        // 等待所有任务完成
        for task in tasks {
            let result = task.await.unwrap();
            assert!(result.is_ok());
        }

        // 验证所有标签都已正确更新
        let updated_memo = db
            .lock()
            .await
            .get_memo("test_user", &memo_id)
            .await
            .unwrap();
        let updated_tags = updated_memo.tags();

        assert_eq!(updated_tags.len(), 3);
        assert!(updated_tags.contains(&"新标签1".to_string()));
        assert!(updated_tags.contains(&"新标签2".to_string()));
        assert!(updated_tags.contains(&"新标签3".to_string()));
        assert!(!updated_tags.contains(&"标签1".to_string()));
        assert!(!updated_tags.contains(&"标签2".to_string()));
        assert!(!updated_tags.contains(&"标签3".to_string()));
    }

    #[tokio::test]
    async fn test_nested_tag_operations() {
        // 创建临时目录
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().to_str().unwrap();

        // 创建MdDb实例
        let mut db = MdDb::new(db_path.to_string()).await;

        // 创建用户
        let user_info = UserCreate {
            username: "test_user".to_string(),
            password: "test_password_hash".to_string(),
            nickname: Some("测试用户".to_string()),
        };
        db.create_user(user_info).await.unwrap();

        // 创建带有嵌套标签的笔记
        let memo1 = MemoCreate {
            content: "内容1".to_string(),
            tags: vec!["父标签".to_string()],
        };
        let memo2 = MemoCreate {
            content: "内容2".to_string(),
            tags: vec!["父标签/子标签1".to_string()],
        };
        let memo3 = MemoCreate {
            content: "内容3".to_string(),
            tags: vec!["父标签/子标签2".to_string()],
        };
        let memo4 = MemoCreate {
            content: "内容4".to_string(),
            tags: vec!["父标签/子标签1/孙标签".to_string()],
        };

        let memo_id1 = *db.create_memo("test_user", memo1, 1).await.unwrap().id();
        let memo_id2 = *db.create_memo("test_user", memo2, 2).await.unwrap().id();
        let memo_id3 = *db.create_memo("test_user", memo3, 3).await.unwrap().id();
        let memo_id4 = *db.create_memo("test_user", memo4, 4).await.unwrap().id();

        // 创建标签树并构建
        let mut tag_tree = TagTree::new("test_user");
        tag_tree.build(&db).await.unwrap();

        // 验证标签树结构
        let tags = tag_tree.get_tags();
        assert!(tags.contains(&"父标签".to_string()));
        assert!(tags.contains(&"父标签/子标签1".to_string()));
        assert!(tags.contains(&"父标签/子标签2".to_string()));
        assert!(tags.contains(&"父标签/子标签1/孙标签".to_string()));

        // 验证父标签下的笔记 - 应包含所有子标签下的笔记
        let parent_memos = tag_tree.get_memo_ids("父标签").unwrap();
        assert_eq!(parent_memos.len(), 4);
        assert!(parent_memos.contains(&&memo_id1));
        assert!(parent_memos.contains(&&memo_id2));
        assert!(parent_memos.contains(&&memo_id3));
        assert!(parent_memos.contains(&&memo_id4));

        // 验证子标签下的笔记
        let child1_memos = tag_tree.get_memo_ids("父标签/子标签1").unwrap();
        assert_eq!(child1_memos.len(), 2);
        assert!(child1_memos.contains(&&memo_id2));
        assert!(child1_memos.contains(&&memo_id4));

        let child2_memos = tag_tree.get_memo_ids("父标签/子标签2").unwrap();
        assert_eq!(child2_memos.len(), 1);
        assert!(child2_memos.contains(&&memo_id3));

        let grandchild_memos = tag_tree.get_memo_ids("父标签/子标签1/孙标签").unwrap();
        assert_eq!(grandchild_memos.len(), 1);
        assert!(grandchild_memos.contains(&&memo_id4));

        // 测试更新嵌套标签
        tag_tree
            .upd_tag_and_save("父标签/子标签1", "父标签/新子标签", &mut db)
            .await
            .unwrap();

        // 验证标签更新后的结构
        let updated_tags = tag_tree.get_tags();
        assert!(updated_tags.contains(&"父标签".to_string()));
        assert!(!updated_tags.contains(&"父标签/子标签1".to_string()));
        assert!(updated_tags.contains(&"父标签/新子标签".to_string()));
        assert!(updated_tags.contains(&"父标签/子标签2".to_string()));
        assert!(!updated_tags.contains(&"父标签/子标签1/孙标签".to_string()));
        assert!(updated_tags.contains(&"父标签/新子标签/孙标签".to_string()));

        // 验证更新后的笔记标签
        let memo2_updated = db.get_memo("test_user", &memo_id2).await.unwrap();
        let memo2_tags = memo2_updated.tags();
        assert!(memo2_tags.contains(&"父标签/新子标签".to_string()));
        assert!(!memo2_tags.contains(&"父标签/子标签1".to_string()));

        let memo4_updated = db.get_memo("test_user", &memo_id4).await.unwrap();
        let memo4_tags = memo4_updated.tags();
        assert!(memo4_tags.contains(&"父标签/新子标签/孙标签".to_string()));
        assert!(!memo4_tags.contains(&"父标签/子标签1/孙标签".to_string()));
    }

    #[tokio::test]
    async fn test_large_tag_tree_performance() {
        // 创建临时目录
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().to_str().unwrap();

        // 创建MdDb实例
        let mut db = MdDb::new(db_path.to_string()).await;

        // 创建用户
        let user_info = UserCreate {
            username: "test_user".to_string(),
            password: "test_password_hash".to_string(),
            nickname: Some("测试用户".to_string()),
        };
        db.create_user(user_info).await.unwrap();

        // 创建标签树
        let mut tag_tree = TagTree::new("test_user");

        // 生成大量笔记和标签
        let mut memo_ids = Vec::new();
        let categories = ["工作", "学习", "生活", "项目", "兴趣"];
        let subcategories = ["计划", "笔记", "总结", "想法", "资料"];

        let start_time = std::time::Instant::now();

        // 创建100个笔记，每个有多个标签
        for i in 1..=100 {
            // 为每个笔记创建2-4个标签
            let mut tags = Vec::new();
            let num_tags = 2 + (i % 3); // 2, 3 或 4个标签

            for j in 0..num_tags {
                let category_idx = (i + j) % categories.len();
                let subcategory_idx = (i * j) % subcategories.len();

                // 创建不同层级的标签
                if j % 3 == 0 {
                    // 一级标签
                    tags.push(categories[category_idx].to_string());
                } else if j % 3 == 1 {
                    // 二级标签
                    let tag = format!(
                        "{}/{}",
                        categories[category_idx], subcategories[subcategory_idx]
                    );
                    tags.push(tag);
                } else {
                    // 三级标签
                    let tag = format!(
                        "{}/{}/{}",
                        categories[category_idx], subcategories[subcategory_idx], i
                    );
                    tags.push(tag);
                }
            }

            // 创建笔记
            let memo = MemoCreate {
                content: format!("测试内容 {}", i),
                tags: tags.clone(),
            };

            let memo_id = *db
                .create_memo("test_user", memo, i as MemoId)
                .await
                .unwrap()
                .id();
            memo_ids.push((memo_id, tags));
        }

        // 构建标签树
        tag_tree.build(&db).await.unwrap();

        let build_duration = start_time.elapsed();
        println!("构建100个笔记的标签树耗时: {:?}", build_duration);

        // 验证标签树结构
        let tags = tag_tree.get_tags();
        assert!(tags.len() > 5); // 至少有5个一级标签

        // 测试获取标签下的笔记性能
        let query_start = std::time::Instant::now();

        // 查询每个一级标签下的笔记
        for category in categories.iter() {
            let memos = tag_tree.get_memo_ids(category).unwrap();
            assert!(!memos.is_empty());
        }

        // 查询一些二级标签下的笔记
        for i in 0..3 {
            let tag = format!("{}/{}", categories[i], subcategories[i]);
            if let Ok(memos) = tag_tree.get_memo_ids(&tag) {
                // 有些组合可能没有笔记，所以用if let
                println!("标签 {} 下有 {} 个笔记", tag, memos.len());
            }
        }

        let query_duration = query_start.elapsed();
        println!("查询标签树耗时: {:?}", query_duration);

        // 测试更新标签性能
        let update_start = std::time::Instant::now();

        // 更新一个常用的一级标签
        let result = tag_tree.upd_tag_and_save("工作", "职场", &mut db).await;
        assert!(result.is_ok());

        let update_duration = update_start.elapsed();
        println!("更新标签耗时: {:?}", update_duration);

        // 验证标签已更新
        let updated_tags = tag_tree.get_tags();
        assert!(updated_tags.contains(&"职场".to_string()));
        assert!(!updated_tags.contains(&"工作".to_string()));

        // 检查所有原来带"工作"标签的笔记是否已更新
        for (id, old_tags) in memo_ids {
            if old_tags
                .iter()
                .any(|t| t == "工作" || t.starts_with("工作/"))
            {
                let memo = db.get_memo("test_user", &id).await.unwrap();
                let new_tags = memo.tags();

                // 确认没有旧标签
                assert!(
                    !new_tags
                        .iter()
                        .any(|t| t == "工作" || t.starts_with("工作/"))
                );

                // 确认有新标签
                if old_tags.contains(&"工作".to_string()) {
                    assert!(new_tags.contains(&"职场".to_string()));
                }

                // 检查子标签是否更新
                for old_tag in old_tags {
                    if old_tag.starts_with("工作/") {
                        let new_tag = old_tag.replace("工作/", "职场/");
                        assert!(new_tags.contains(&new_tag));
                    }
                }
            }
        }
    }
}
