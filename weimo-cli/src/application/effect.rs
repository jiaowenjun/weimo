use crate::model::{MemoCreate, MemoId, UserCreate, UserLogin};

#[derive(Debug, Clone)]
pub enum Effect {
    AutoLogin,
    Login(UserLogin),
    Register(UserCreate),
    RefreshAll,
    LoadMemoIds { tag: Option<String> },
    LoadNextPage { desired_select: usize },
    LoadMemo { id: MemoId },
    CreateMemo(MemoCreate),
    UpdateMemo { id: MemoId, info: MemoCreate },
    DeleteMemo { id: MemoId },
    ClearSession,
}
