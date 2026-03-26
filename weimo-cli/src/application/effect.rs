use crate::application::command::{MemoListFilter, MemoListLoadReason};
use crate::model::{MemoCreate, MemoId, UserCreate, UserLogin};

#[derive(Debug, Clone)]
pub enum Effect {
    AutoLogin,
    Login(UserLogin),
    Register(UserCreate),
    RefreshAll,
    LoadMemoList {
        filter: MemoListFilter,
        reason: MemoListLoadReason,
    },
    LoadNextPage {
        desired_select: usize,
    },
    LoadMemo {
        id: MemoId,
    },
    CreateMemo(MemoCreate),
    UpdateMemo {
        id: MemoId,
        info: MemoCreate,
    },
    DeleteMemo {
        id: MemoId,
    },
    ClearSession,
}
