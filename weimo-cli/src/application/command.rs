use crate::model::{
    Memo, MemoCreate, MemoId, MemoSearchPage, TreeMeta, User, UserCreate, UserLogin,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoListFilter {
    pub tag: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoListLoadReason {
    TagChanged,
    SearchApplied,
    SearchCleared,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandToken {
    pub epoch: u64,
    pub request_id: u64,
}

#[derive(Debug, Clone)]
pub enum Command {
    AutoLogin {
        token: CommandToken,
    },
    Login {
        token: CommandToken,
        username: String,
        info: UserLogin,
    },
    Register {
        token: CommandToken,
        info: UserCreate,
    },
    RefreshAll {
        token: CommandToken,
        keep_selected: Option<String>,
        filter: MemoListFilter,
        page_size: usize,
    },
    LoadMemoList {
        token: CommandToken,
        filter: MemoListFilter,
        reason: MemoListLoadReason,
        page_size: usize,
    },
    LoadNextPage {
        token: CommandToken,
        filter: MemoListFilter,
        cursor: String,
        page_size: usize,
        desired_select: usize,
    },
    LoadMemo {
        token: CommandToken,
        id: MemoId,
    },
    CreateMemo {
        token: CommandToken,
        info: MemoCreate,
    },
    UpdateMemo {
        token: CommandToken,
        id: MemoId,
        info: MemoCreate,
    },
    DeleteMemo {
        token: CommandToken,
        id: MemoId,
    },
    ClearSession {
        token: CommandToken,
    },
}

impl Command {}

#[derive(Debug, Clone)]
pub struct MemoPayload {
    pub id: MemoId,
    pub ct: String,
    pub mt: String,
    pub tags: Vec<String>,
    pub content: String,
}

impl From<Memo> for MemoPayload {
    fn from(value: Memo) -> Self {
        Self {
            id: value.id,
            ct: value.ct,
            mt: value.mt,
            tags: value.tags,
            content: value.content,
        }
    }
}

impl From<MemoPayload> for Memo {
    fn from(value: MemoPayload) -> Self {
        Self {
            id: value.id,
            ct: value.ct,
            mt: value.mt,
            tags: value.tags,
            content: value.content,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MemoSearchPagePayload {
    pub items: Vec<MemoPayload>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
    pub total_count: usize,
}

impl From<MemoSearchPage> for MemoSearchPagePayload {
    fn from(value: MemoSearchPage) -> Self {
        Self {
            items: value.items.into_iter().map(Into::into).collect(),
            next_cursor: value.next_cursor,
            has_more: value.has_more,
            total_count: value.total_count,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RefreshAllData {
    pub me: Option<User>,
    pub tag_meta: Option<TreeMeta>,
    pub first_page: MemoSearchPagePayload,
}

#[derive(Debug, Clone)]
pub struct LoadMemoListData {
    pub first_page: MemoSearchPagePayload,
}

#[derive(Debug, Clone)]
pub struct LoadNextPageData {
    pub page: MemoSearchPagePayload,
    pub desired_select: usize,
}

#[derive(Debug)]
pub enum CommandResult {
    AutoLogin {
        token: CommandToken,
        result: Result<(), String>,
    },
    Login {
        token: CommandToken,
        result: Result<(), String>,
    },
    Register {
        token: CommandToken,
        result: Result<(), String>,
    },
    RefreshAll {
        token: CommandToken,
        keep_selected: Option<String>,
        result: Result<RefreshAllData, String>,
    },
    LoadMemoList {
        token: CommandToken,
        reason: MemoListLoadReason,
        result: Result<LoadMemoListData, String>,
    },
    LoadNextPage {
        token: CommandToken,
        result: Result<LoadNextPageData, String>,
    },
    LoadMemo {
        token: CommandToken,
        id: MemoId,
        result: Result<MemoPayload, String>,
    },
    CreateMemo {
        token: CommandToken,
        result: Result<MemoId, String>,
    },
    UpdateMemo {
        token: CommandToken,
        id: MemoId,
        info: MemoCreate,
        result: Result<MemoId, String>,
    },
    DeleteMemo {
        token: CommandToken,
        id: MemoId,
        result: Result<MemoId, String>,
    },
    ClearSession {
        token: CommandToken,
    },
}

impl CommandResult {
    pub fn token(&self) -> CommandToken {
        match self {
            Self::AutoLogin { token, .. }
            | Self::Login { token, .. }
            | Self::Register { token, .. }
            | Self::RefreshAll { token, .. }
            | Self::LoadMemoList { token, .. }
            | Self::LoadNextPage { token, .. }
            | Self::LoadMemo { token, .. }
            | Self::CreateMemo { token, .. }
            | Self::UpdateMemo { token, .. }
            | Self::DeleteMemo { token, .. }
            | Self::ClearSession { token, .. } => *token,
        }
    }
}
