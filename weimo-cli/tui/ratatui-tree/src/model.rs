use std::collections::HashMap;
use std::hash::Hash;

#[derive(Debug, Clone)]
pub struct TreeNode<Id, T> {
    pub id: Id,
    pub label: String,
    pub value: T,
    pub children: Vec<TreeNode<Id, T>>,
}

impl<Id, T> TreeNode<Id, T> {
    pub fn new(id: Id, label: impl Into<String>, value: T) -> Self {
        Self {
            id,
            label: label.into(),
            value,
            children: Vec::new(),
        }
    }

    pub fn children(mut self, children: Vec<TreeNode<Id, T>>) -> Self {
        self.children = children;
        self
    }
}

#[derive(Debug, Clone)]
pub(crate) struct TreeRow<Id> {
    pub(crate) id: Id,
    pub(crate) label: String,
    pub(crate) depth: usize,
    pub(crate) has_children: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct TreeIndex<Id> {
    pub(crate) parent: HashMap<Id, Option<Id>>,
    pub(crate) children: HashMap<Id, Vec<Id>>,
}

impl<Id> Default for TreeIndex<Id> {
    fn default() -> Self {
        Self {
            parent: HashMap::new(),
            children: HashMap::new(),
        }
    }
}

impl<Id: Eq + Hash + Clone> TreeIndex<Id> {
    pub(crate) fn build<T>(root: &TreeNode<Id, T>) -> Self {
        let mut out = Self::default();
        build_index_walk(root, None, &mut out.parent, &mut out.children);
        out
    }

    pub fn has_children(&self, id: &Id) -> bool {
        self.children
            .get(id)
            .is_some_and(|children| !children.is_empty())
    }

    pub fn parent_of(&self, id: &Id) -> Option<Id> {
        self.parent.get(id).and_then(|p| p.clone())
    }

    pub fn first_child_of(&self, id: &Id) -> Option<Id> {
        self.children
            .get(id)
            .and_then(|children| children.first().cloned())
    }

    pub fn next_sibling_of(&self, id: &Id) -> Option<Id> {
        let parent = self.parent.get(id)?.as_ref()?;
        let siblings = self.children.get(parent)?;
        let idx = siblings.iter().position(|sibling| sibling == id)?;
        siblings.get(idx + 1).cloned()
    }

    pub fn prev_sibling_of(&self, id: &Id) -> Option<Id> {
        let parent = self.parent.get(id)?.as_ref()?;
        let siblings = self.children.get(parent)?;
        let idx = siblings.iter().position(|sibling| sibling == id)?;
        idx.checked_sub(1)
            .and_then(|prev| siblings.get(prev).cloned())
    }
}

fn build_index_walk<Id: Eq + Hash + Clone, T>(
    node: &TreeNode<Id, T>,
    parent: Option<&Id>,
    out_parent: &mut HashMap<Id, Option<Id>>,
    out_children: &mut HashMap<Id, Vec<Id>>,
) {
    out_parent.insert(node.id.clone(), parent.cloned());
    out_children.insert(
        node.id.clone(),
        node.children.iter().map(|c| c.id.clone()).collect(),
    );
    for child in &node.children {
        build_index_walk(child, Some(&node.id), out_parent, out_children);
    }
}

pub(crate) fn flatten_visible<Id: Eq + Hash + Clone, T>(
    root: Option<&TreeNode<Id, T>>,
    expanded: &std::collections::HashSet<Id>,
) -> Vec<TreeRow<Id>> {
    let mut out = Vec::new();
    let Some(r) = root else {
        return out;
    };
    flatten_walk(r, 0, expanded, &mut out);
    out
}

fn flatten_walk<Id: Eq + Hash + Clone, T>(
    node: &TreeNode<Id, T>,
    depth: usize,
    expanded: &std::collections::HashSet<Id>,
    out: &mut Vec<TreeRow<Id>>,
) {
    let has_children = !node.children.is_empty();
    out.push(TreeRow {
        id: node.id.clone(),
        label: node.label.clone(),
        depth,
        has_children,
    });
    if !has_children {
        return;
    }
    if !expanded.contains(&node.id) {
        return;
    }
    for child in &node.children {
        flatten_walk(child, depth + 1, expanded, out);
    }
}
