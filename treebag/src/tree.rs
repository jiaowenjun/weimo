use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

use crate::{
    error::{TreeError, TreeResult},
    node::{Node, NodeId},
    treeview::TreeView,
};

/// 路径分隔符
const PATH_SEP: &str = "/";
/// 根节点索引
pub(crate) const ROOT_ID: NodeId = 0;

#[derive(Debug)]
/// 一棵用于管理“分层路径 -> 数据项”的树。
///
/// `Tree` 主要面向类似“标签/分类”的场景：每个节点对应一个路径片段（如 `"work"`、`"project"`），
/// 数据项（`T`）可以挂载在任意节点上；同一个数据项也可以同时关联到多个路径。
///
/// ## 路径规则
///
/// - 路径使用 `/` 作为分隔符，例如 `"work/project/urgent"`。
/// - 路径会按 `/` 拆分，并忽略空片段（例如 `"a//b"` 等价于 `"a/b"`）。
/// - 空路径 `""` 表示根节点；根节点的路径字符串为 [`Tree::new`] 的 `root_name`。
///
/// ## 数据项约束
///
/// 当前公开 API 需要 `T: Eq + Hash + Clone`：
/// - 通过 [`Tree::add_item`] 添加时会对 `T` 做 `clone`（因为同一项可能被挂到多个路径上）。
/// - 每个节点内部用集合语义存储数据项：重复添加同一项不会产生重复记录。
pub struct Tree<T> {
    arena: Vec<Node<T>>,
    /// (ParentID, ChildName) -> ChildID
    child_index: HashMap<(NodeId, String), NodeId>,
}

/// 公开 API
impl<T: Eq + Hash + Clone> Tree<T> {
    /// 创建一棵新的树，并设置根节点名称。
    ///
    /// `root_name` 仅影响根节点的显示/路径字符串表示：
    /// - 根节点可用空路径 `""` 访问；
    /// - 根节点的路径字符串为 `root_name`。
    pub fn new(root_name: &str) -> Self {
        Self {
            arena: vec![Node::new_root(root_name)],
            child_index: HashMap::new(),
        }
    }

    /// 将 `old_path` 对应的节点（含其子树）移动/合并到 `new_path`。
    ///
    /// 如果 `new_path` 不存在，会自动创建；若 `new_path` 已存在，则会执行“合并”：
    /// - 把旧节点的所有数据项并入新节点；
    /// - 对同名子节点递归合并；
    /// - 其余子节点整体迁移到新节点名下。
    ///
    /// # Errors
    ///
    /// - 当 `old_path` 不存在时返回 [`TreeError::PathError`]。
    /// - 不能把根节点合并到其它节点。
    /// - 不能把一个节点合并到它的后代节点上。
    pub fn move_path(&mut self, old_path: &str, new_path: &str) -> TreeResult<()> {
        let old_node_id = self
            .find_by_path(old_path)
            .ok_or(TreeError::PathError(format!("路径 {old_path} 不存在")))?;
        let new_node_id = self.make_by_path(new_path);
        self.merge(old_node_id, new_node_id)
    }

    /// 将一个数据项关联到多个路径上（路径不存在会被自动创建）。
    ///
    /// 同一数据项在同一路径下重复添加不会产生重复记录。
    pub fn add_item(&mut self, item: &T, paths: &[String]) {
        for path in paths {
            let node_id = self.make_by_path(path);
            self.get_node_mut(node_id).add_item(item.clone());
        }
    }

    /// 从多个路径中删除数据项的关联关系。
    ///
    /// - 若路径不存在会被忽略（不会报错）。
    /// - 若该路径下不存在该数据项也不会报错。
    pub fn delete_item(&mut self, item: &T, paths: &[String]) {
        for path in paths {
            if let Some(node_id) = self.find_by_path(path) {
                self.get_node_mut(node_id).remove_item(item);
            }
        }
    }

    /// 更新数据项的路径：从 `old_paths` 删除，并添加到 `new_paths`。
    ///
    /// 该操作等价于依次调用 [`Tree::delete_item`] 与 [`Tree::add_item`]。
    pub fn move_item(&mut self, item: &T, old_paths: &[String], new_paths: &[String]) {
        self.delete_item(item, old_paths);
        self.add_item(item, new_paths);
    }

    /// 获取 `path` 下的所有数据项（包含其所有子节点的集合并集）。
    ///
    /// 返回值是对树内部数据项的引用集合，生命周期与 `&self` 绑定。
    ///
    /// # Errors
    ///
    /// 当 `path` 不存在时返回 [`TreeError::PathError`]。
    pub fn get_items(&self, path: &str) -> TreeResult<HashSet<&T>> {
        let node_id = self
            .find_by_path(path)
            .ok_or(TreeError::PathError(format!("路径 {path} 不存在")))?;
        Ok(self.get_node_items(node_id))
    }

    /// 获取 `path` 对应节点**自身**背包中的数据项（不包含子节点）。
    ///
    /// 若需子树并集，请使用 [`Tree::get_items`]。
    ///
    /// # Errors
    ///
    /// 当 `path` 不存在时返回 [`TreeError::PathError`]。
    pub fn get_bag(&self, path: &str) -> TreeResult<HashSet<&T>> {
        let node_id = self
            .find_by_path(path)
            .ok_or(TreeError::PathError(format!("路径 {path} 不存在")))?;
        Ok(self.get_node(node_id).iter_bag().collect())
    }

    /// 获取包含指定数据项的所有路径（按字典序排序）。
    ///
    /// 如果数据项存在于根节点，则会包含根节点路径（即 `root_name`）。
    pub fn get_item_paths(&self, item: &T) -> Vec<String> {
        let mut paths = Vec::new();
        let mut stack = vec![ROOT_ID];

        while let Some(curr_id) = stack.pop() {
            let node = self.get_node(curr_id);

            if node.contains(item) {
                paths.push(self.get_node_path(curr_id));
            }

            for &child_id in node.iter_children() {
                stack.push(child_id);
            }
        }

        paths.sort();
        paths
    }

    /// 列出所有“非空节点”的路径（按字典序排序）。
    ///
    /// 这里的“非空”指该节点自身直接挂载了至少一个数据项；
    /// 不包含仅因子节点非空而自身为空的节点。
    pub fn list_paths(&self) -> Vec<String> {
        let mut paths = Vec::new();
        let mut stack = vec![ROOT_ID];

        while let Some(curr_id) = stack.pop() {
            let node = self.get_node(curr_id);
            if !node.is_empty() {
                paths.push(self.get_node_path(curr_id));
            }

            for &child_id in node.iter_children() {
                stack.push(child_id);
            }
        }

        paths.sort();
        paths
    }

    /// 构造一个用于展示的 [`TreeView`]。
    pub fn view(&self) -> TreeView {
        TreeView::from_tree(self)
    }

    /// 打印树状结构（节点名称与数据项数量）。
    ///
    /// 实际输出格式由 [`TreeView`] 决定。
    pub fn print(&self) {
        self.view().print();
    }
}

impl<T: Eq + Hash + Clone> Default for Tree<T> {
    fn default() -> Self {
        Self::new("root")
    }
}

/// 内部 API（只读）
impl<T: Eq + Hash + Clone> Tree<T> {
    /// 获取节点的不可变引用
    ///
    /// **类别：节点访问器**
    pub(crate) fn get_node(&self, node_id: NodeId) -> &Node<T> {
        &self.arena[node_id]
    }

    /// 获取指定节点的路径字符串
    ///
    /// **类别：路径操作（私有）**
    pub(crate) fn get_node_path(&self, node_id: NodeId) -> String {
        if self.is_root(node_id) || self.is_root(self.get_parent_id(node_id)) {
            return self.get_node_name(node_id).to_string();
        }

        let mut curr_id = node_id;
        let mut names = Vec::new();

        while !self.is_root(curr_id) {
            names.push(self.get_node_name(curr_id));
            curr_id = self.get_parent_id(curr_id);
        }

        names.reverse();
        names.join(PATH_SEP)
    }

    /// 获取指定节点及其所有子节点中的数据项
    ///
    /// **类别：辅助函数**
    pub(crate) fn get_node_items(&self, node_id: NodeId) -> HashSet<&T> {
        let mut items = HashSet::new();
        let mut stack = vec![node_id];

        while let Some(curr_id) = stack.pop() {
            let node = self.get_node(curr_id);
            items.extend(node.iter_bag());

            for &child_id in node.iter_children() {
                stack.push(child_id);
            }
        }

        items
    }

    pub(crate) fn get_tree_item_counts(&self) -> Vec<usize> {
        let node_count = self.arena.len();
        let mut counts = vec![0; node_count];
        let mut subtree_sets: Vec<Option<HashSet<&T>>> = vec![None; node_count];

        let mut stack = vec![(ROOT_ID, false)];

        while let Some((node_id, visited)) = stack.pop() {
            if !visited {
                stack.push((node_id, true));
                for &child_id in self.get_node(node_id).iter_children() {
                    stack.push((child_id, false));
                }
                continue;
            }

            let node = self.get_node(node_id);
            let mut set: HashSet<&T> = node.iter_bag().collect();

            for &child_id in node.iter_children() {
                let mut child_set = subtree_sets[child_id]
                    .take()
                    .expect("child subtree set should be computed before parent");

                if set.len() < child_set.len() {
                    std::mem::swap(&mut set, &mut child_set);
                }

                set.extend(child_set);
            }

            counts[node_id] = set.len();
            subtree_sets[node_id] = Some(set);
        }

        counts
    }
}

/// 私有 API（只读）
impl<T: Eq + Hash + Clone> Tree<T> {
    /// 获取节点名
    fn get_node_name(&self, node_id: NodeId) -> &str {
        self.get_node(node_id).name()
    }

    /// 获取节点的父ID
    fn get_parent_id(&self, node_id: NodeId) -> NodeId {
        self.get_node(node_id).parent_id()
    }

    /// 根据名称查找子节点
    fn find_child_id(&self, parent_id: NodeId, child_name: &str) -> Option<NodeId> {
        self.child_index
            .get(&(parent_id, child_name.to_string()))
            .copied()
    }

    /// 根据路径查找节点ID
    fn find_by_path(&self, path: &str) -> Option<NodeId> {
        if path.is_empty() {
            return Some(ROOT_ID);
        }

        let mut curr_id = ROOT_ID;
        for name in path.split(PATH_SEP).filter(|s| !s.is_empty()) {
            curr_id = self.find_child_id(curr_id, name)?;
        }
        Some(curr_id)
    }

    /// 判断是否为根节点
    fn is_root(&self, node_id: NodeId) -> bool {
        node_id == ROOT_ID
    }

    /// 判断一个节点是否是另一个节点的祖先
    fn is_ancestor(&self, ancestor_id: NodeId, decendant_id: NodeId) -> bool {
        if ancestor_id == decendant_id {
            return false;
        }
        if self.is_root(ancestor_id) {
            return true;
        }
        if self.is_root(decendant_id) {
            return false;
        }

        let mut curr_id = self.get_parent_id(decendant_id);
        while !self.is_root(curr_id) {
            if curr_id == ancestor_id {
                return true;
            }
            curr_id = self.get_parent_id(curr_id);
        }
        false
    }
}

/// 私有 API
impl<T: Eq + Hash + Clone> Tree<T> {
    /// 获取节点的可变引用
    fn get_node_mut(&mut self, node_id: NodeId) -> &mut Node<T> {
        &mut self.arena[node_id]
    }

    /// 根据路径字符串创建或查找节点，返回节点ID
    fn make_by_path(&mut self, path: &str) -> NodeId {
        if path.is_empty() {
            return ROOT_ID;
        }

        let mut curr_id = ROOT_ID;
        for name in path.split(PATH_SEP).filter(|s| !s.is_empty()) {
            curr_id = self
                .find_child_id(curr_id, name)
                .unwrap_or_else(|| self.create_node(name, curr_id));
        }
        curr_id
    }

    /// 为新节点分配唯一的ID
    fn alloc_id(&mut self, node: Node<T>) -> NodeId {
        let next_id = self.arena.len();
        self.arena.push(node);
        next_id
    }

    /// 创建新节点并将其添加到父节点下
    fn create_node(&mut self, name: &str, parent_id: NodeId) -> NodeId {
        let node_id = self.alloc_id(Node::new(name, parent_id));
        self.arena[parent_id].link_child(node_id);
        self.child_index
            .insert((parent_id, name.to_string()), node_id);
        node_id
    }

    /// 从父节点的子节点列表中移除指定节点
    fn unlink(&mut self, node_id: NodeId) -> bool {
        if self.is_root(node_id) {
            return false;
        }

        let parent_id = self.get_parent_id(node_id);
        let node_name = self.get_node_name(node_id).to_string();
        self.arena[parent_id].unlink_child(&node_id);
        self.child_index.remove(&(parent_id, node_name));

        true
    }

    /// 将源节点及其子树合并到目标节点
    fn merge(&mut self, src_id: NodeId, target_id: NodeId) -> TreeResult<()> {
        if src_id == target_id {
            return Ok(());
        }
        if self.is_root(src_id) {
            return Err(TreeError::MergeError("不能合并根节点".to_string()));
        }
        if self.is_ancestor(src_id, target_id) {
            return Err(TreeError::MergeError("不能合并到后代".to_string()));
        }

        self.unlink(src_id);

        let mut children_to_move = Vec::new();
        let mut children_to_merge = Vec::new();

        for &src_child_id in self.get_node(src_id).iter_children() {
            if let Some(target_child_id) =
                self.find_child_id(target_id, self.get_node_name(src_child_id))
            {
                children_to_merge.push((src_child_id, target_child_id));
            } else {
                children_to_move.push(src_child_id);
            }
        }

        let src_bag = self.get_node_mut(src_id).take_bag();
        self.get_node_mut(target_id).merge_bag(src_bag);

        for src_child_id in children_to_move {
            let child_name = self.get_node_name(src_child_id).to_string();
            self.child_index.remove(&(src_id, child_name.clone()));

            self.get_node_mut(src_child_id).set_parent_id(target_id);
            self.get_node_mut(target_id).link_child(src_child_id);

            self.child_index
                .insert((target_id, child_name), src_child_id);
        }

        for (src_child_id, target_child_id) in children_to_merge {
            self.merge(src_child_id, target_child_id)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::TreeError;

    /// 【基础功能】测试创建新的标签树
    #[test]
    fn test_new_tree() {
        let tree = Tree::<usize>::new("tags");
        assert_eq!(tree.list_paths().len(), 0);
    }

    /// 【基础功能】测试默认创建标签树
    #[test]
    fn test_default_tree() {
        let tree: Tree<usize> = Tree::default();
        assert_eq!(tree.list_paths().len(), 0);
    }

    /// 【路径操作】测试根节点路径
    #[test]
    fn test_path_root() {
        let tree = Tree::<usize>::new("tags");
        let root_id = 0;
        assert_eq!(tree.get_node_path(root_id), "tags");
    }

    /// 【路径操作】测试单层路径
    #[test]
    fn test_path_single_level() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);

        let paths = tree.list_paths();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "work");
    }

    /// 【路径操作】测试多层路径
    #[test]
    fn test_path_multi_level() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work/project".to_string()]);

        let paths = tree.list_paths();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "work/project");
    }

    /// 【路径操作】测试成功更新路径
    #[test]
    fn test_update_path_success() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);

        let result = tree.move_path("work", "job");
        assert!(result.is_ok());

        let paths = tree.get_item_paths(&1);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "job");
    }

    /// 【路径操作】测试更新不存在的路径
    #[test]
    fn test_update_path_nonexistent() {
        let mut tree = Tree::<usize>::new("tags");
        let result = tree.move_path("nonexistent", "newpath");
        assert!(result.is_err());
        match result {
            Err(TreeError::PathError(msg)) => {
                assert!(msg.contains("nonexistent"));
            }
            _ => panic!("Expected PathError"),
        }
    }

    /// 【路径操作】测试更新到祖先节点
    #[test]
    fn test_update_path_to_ancestor() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work/project".to_string()]);

        let result = tree.move_path("work/project", "work");
        assert!(result.is_ok());

        let paths = tree.get_item_paths(&1);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "work");
    }

    /// 【路径操作】测试更新到后代节点（应失败）
    #[test]
    fn test_update_path_to_descendant() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);
        tree.add_item(&2, &["work/project".to_string()]);

        let result = tree.move_path("work", "work/project");
        assert!(result.is_err());
        match result {
            Err(TreeError::MergeError(msg)) => {
                assert!(msg.contains("后代"));
            }
            _ => panic!("Expected MergeError"),
        }
    }

    /// 【路径操作】测试更新到根节点
    #[test]
    fn test_update_path_to_root() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);

        let result = tree.move_path("work", "");
        assert!(result.is_ok());

        let paths = tree.get_item_paths(&1);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "tags");
    }

    /// 【数据项管理】测试添加数据项到单个路径
    #[test]
    fn test_add_item_single_path() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);

        let items = tree.get_items("work").unwrap();
        assert_eq!(items.len(), 1);
        assert!(items.contains(&1));
    }

    /// 【数据项管理】测试添加数据项到多个路径
    #[test]
    fn test_add_item_multiple_paths() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string(), "urgent".to_string()]);

        let work_items = tree.get_items("work").unwrap();
        assert_eq!(work_items.len(), 1);
        assert!(work_items.contains(&1));

        let urgent_items = tree.get_items("urgent").unwrap();
        assert_eq!(urgent_items.len(), 1);
        assert!(urgent_items.contains(&1));
    }

    /// 【数据项管理】测试添加数据项时自动创建路径
    #[test]
    fn test_add_item_creates_path() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work/project/urgent".to_string()]);

        let paths = tree.list_paths();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "work/project/urgent");

        let items = tree.get_items("work/project/urgent").unwrap();
        assert_eq!(items.len(), 1);
        assert!(items.contains(&1));
    }

    /// 【数据项管理】测试从单个路径删除数据项
    #[test]
    fn test_delete_item_single_path() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);
        tree.delete_item(&1, &["work".to_string()]);

        let items = tree.get_items("work").unwrap();
        assert_eq!(items.len(), 0);
    }

    /// 【数据项管理】测试从不存在的路径删除数据项
    #[test]
    fn test_delete_item_nonexistent_path() {
        let mut tree = Tree::<usize>::new("tags");
        tree.delete_item(&1, &["nonexistent".to_string()]);

        assert_eq!(tree.list_paths().len(), 0);
    }

    /// 【数据项管理】测试成功获取路径下的数据项
    #[test]
    fn test_get_items_success() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);
        tree.add_item(&2, &["work".to_string()]);

        let items = tree.get_items("work").unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.contains(&1));
        assert!(items.contains(&2));
    }

    /// 【数据项管理】测试获取数据项包含子路径
    #[test]
    fn test_get_items_includes_descendants() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);
        tree.add_item(&2, &["work/project".to_string()]);

        let items = tree.get_items("work").unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.contains(&1));
        assert!(items.contains(&2));
    }

    /// 【数据项管理】测试从不存在的路径获取数据项（应失败）
    #[test]
    fn test_get_items_nonexistent_path() {
        let tree = Tree::<usize>::new("tags");
        let result = tree.get_items("nonexistent");
        assert!(result.is_err());
        match result {
            Err(TreeError::PathError(msg)) => {
                assert!(msg.contains("nonexistent"));
            }
            _ => panic!("Expected PathError"),
        }
    }

    /// 【查询操作】测试获取单个数据项的标签路径
    #[test]
    fn test_get_item_paths_single() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);

        let paths = tree.get_item_paths(&1);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "work");
    }

    /// 【查询操作】测试获取多个数据项的标签路径
    #[test]
    fn test_get_item_paths_multiple() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["b".to_string(), "a".to_string(), "c".to_string()]);

        let paths = tree.get_item_paths(&1);
        assert_eq!(
            paths,
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
    }

    /// 【查询操作】测试获取不存在数据项的标签路径
    #[test]
    fn test_get_item_paths_nonexistent() {
        let tree = Tree::<usize>::new("tags");
        let paths = tree.get_item_paths(&1);
        assert_eq!(paths.len(), 0);
    }

    /// 【路径规则】路径会忽略空片段（例如 "a//b" 等价 "a/b"）
    #[test]
    fn test_path_normalization_ignores_empty_segments() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["a//b///c".to_string()]);

        let items = tree.get_items("a/b/c").unwrap();
        assert_eq!(items.len(), 1);
        assert!(items.contains(&1));

        let paths = tree.list_paths();
        assert_eq!(paths, vec!["a/b/c".to_string()]);
    }

    /// 【路径操作】移动/合并后旧路径不可达
    #[test]
    fn test_move_path_makes_old_path_unreachable() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work//project".to_string()]);

        tree.move_path("work", "job").unwrap();

        let old = tree.get_items("work");
        assert!(matches!(old, Err(TreeError::PathError(_))));

        let items = tree.get_items("job/project").unwrap();
        assert_eq!(items.len(), 1);
        assert!(items.contains(&1));
    }

    /// 【路径操作】移动后重建旧路径不应与已迁移子树混淆
    #[test]
    fn test_move_path_recreate_old_path_does_not_alias() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work/task".to_string()]);
        tree.add_item(&2, &["job".to_string()]);

        tree.move_path("work", "job").unwrap();

        let old = tree.get_items("work/task");
        assert!(matches!(old, Err(TreeError::PathError(_))));

        let job_task = tree.get_items("job/task").unwrap();
        assert_eq!(job_task.len(), 1);
        assert!(job_task.contains(&1));

        tree.add_item(&3, &["work/task".to_string()]);

        let job_task = tree.get_items("job/task").unwrap();
        assert_eq!(job_task.len(), 1);
        assert!(job_task.contains(&1));

        let work_task = tree.get_items("work/task").unwrap();
        assert_eq!(work_task.len(), 1);
        assert!(work_task.contains(&3));
    }

    /// 【数据项管理】删除不存在的数据项不应影响现有数据项
    #[test]
    fn test_delete_item_nonexistent_item_is_noop() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);
        tree.delete_item(&2, &["work".to_string()]);

        let items = tree.get_items("work").unwrap();
        assert_eq!(items.len(), 1);
        assert!(items.contains(&1));
    }

    /// 【标签合并】测试简单合并两个标签
    #[test]
    fn test_merge_simple() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);
        tree.add_item(&2, &["job".to_string()]);

        let result = tree.move_path("work", "job");
        assert!(result.is_ok());

        let items = tree.get_items("job").unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.contains(&1));
        assert!(items.contains(&2));
    }

    /// 【标签合并】测试递归合并子标签
    #[test]
    fn test_merge_recursive() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work/project".to_string()]);
        tree.add_item(&2, &["job/project".to_string()]);

        let result = tree.move_path("work", "job");
        assert!(result.is_ok());

        let items = tree.get_items("job/project").unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.contains(&1));
        assert!(items.contains(&2));
    }

    /// 【标签合并】测试合并到自身
    #[test]
    fn test_merge_same_node() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);

        let result = tree.move_path("work", "work");
        assert!(result.is_ok());

        let items = tree.get_items("work").unwrap();
        assert_eq!(items.len(), 1);
        assert!(items.contains(&1));
    }

    /// 【标签合并】测试合并根节点（应失败）
    #[test]
    fn test_merge_root_node() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);

        let result = tree.move_path("", "work");
        assert!(result.is_err());
        match result {
            Err(TreeError::MergeError(msg)) => {
                assert!(msg.contains("根节点"));
            }
            _ => panic!("Expected MergeError"),
        }
    }

    /// 【标签合并】测试合并重叠的子节点
    #[test]
    fn test_merge_with_overlapping_children() {
        let mut tree = Tree::<usize>::new("tags");

        tree.add_item(&1, &["work/project".to_string()]);
        tree.add_item(&2, &["work/task".to_string()]);
        tree.add_item(&3, &["job/project".to_string()]);
        tree.add_item(&4, &["job/task".to_string()]);

        let result = tree.move_path("work", "job");
        assert!(result.is_ok());

        let project_items = tree.get_items("job/project").unwrap();
        assert_eq!(project_items.len(), 2);

        let task_items = tree.get_items("job/task").unwrap();
        assert_eq!(task_items.len(), 2);
    }

    /// 【实际场景】测试完整的数据项标签管理工作流
    #[test]
    fn test_comprehensive_workflow() {
        let mut tree = Tree::<usize>::new("tags");

        tree.add_item(&1, &["work".to_string()]);
        tree.add_item(&2, &["work".to_string(), "urgent".to_string()]);
        tree.add_item(&3, &["work/project".to_string()]);

        assert_eq!(tree.list_paths().len(), 3);

        let work_items = tree.get_items("work").unwrap();
        assert_eq!(work_items.len(), 3);

        tree.move_item(&2, &["urgent".to_string()], &["important".to_string()]);

        let paths = tree.get_item_paths(&2);
        assert_eq!(paths.len(), 2);
        assert!(paths.contains(&"work".to_string()));
        assert!(paths.contains(&"important".to_string()));

        assert!(tree.move_path("work", "job").is_ok());

        let items = tree.get_items("job").unwrap();
        assert_eq!(items.len(), 3);
    }

    /// 【实际场景】测试路径重组
    #[test]
    fn test_path_reorganization() {
        let mut tree = Tree::<usize>::new("tags");

        tree.add_item(&1, &["work/project".to_string()]);
        tree.add_item(&2, &["work/task".to_string()]);
        tree.add_item(&3, &["job/project".to_string()]);

        assert!(tree.move_path("work", "job").is_ok());

        let items = tree.get_items("job").unwrap();
        assert_eq!(items.len(), 3);

        let paths = tree.list_paths();
        assert!(paths.contains(&"job/project".to_string()));
        assert!(paths.contains(&"job/task".to_string()));
    }

    /// 【边界情况】测试空路径
    #[test]
    fn test_empty_path() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["".to_string()]);

        let paths = tree.get_item_paths(&1);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], "tags");
    }

    /// 【边界情况】测试重复添加同一数据项
    #[test]
    fn test_duplicate_items() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);
        tree.add_item(&1, &["work".to_string()]);

        let items = tree.get_items("work").unwrap();
        assert_eq!(items.len(), 1);
    }

    /// 【边界情况】测试路径中大量数据项
    #[test]
    fn test_many_items_in_path() {
        let mut tree = Tree::<usize>::new("tags");

        for i in 1..=100 {
            tree.add_item(&i, &["work".to_string()]);
        }

        let items = tree.get_items("work").unwrap();
        assert_eq!(items.len(), 100);
    }

    /// 【边界情况】测试 Tree::print 不 panic
    #[test]
    fn test_print_smoke() {
        let mut tree = Tree::<usize>::new("tags");
        tree.add_item(&1, &["work".to_string()]);
        tree.add_item(&2, &["work/project".to_string()]);
        tree.add_item(&3, &["personal".to_string()]);
        tree.print();
    }

    /// 【边界情况】测试从多个路径中删除部分路径
    #[test]
    fn test_delete_item_from_multiple_paths() {
        let mut tree = Tree::<usize>::new("tags");

        tree.add_item(
            &1,
            &[
                "work".to_string(),
                "urgent".to_string(),
                "important".to_string(),
            ],
        );

        tree.delete_item(&1, &["urgent".to_string()]);

        let paths = tree.get_item_paths(&1);
        assert_eq!(paths.len(), 2);
        assert!(paths.contains(&"work".to_string()));
        assert!(paths.contains(&"important".to_string()));
    }

    /// 【边界情况】测试部分重叠更新
    #[test]
    fn test_update_item_partial_overlap() {
        let mut tree = Tree::<usize>::new("tags");

        tree.add_item(&1, &["work".to_string(), "urgent".to_string()]);

        tree.move_item(&1, &["urgent".to_string()], &["important".to_string()]);

        let paths = tree.get_item_paths(&1);
        assert_eq!(paths.len(), 2);
        assert!(paths.contains(&"work".to_string()));
        assert!(paths.contains(&"important".to_string()));
    }
}
