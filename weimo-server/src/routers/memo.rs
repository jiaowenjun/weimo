use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use crate::data::{Claims, Memo, MemoCreate, MemoDb, MemoId, MemoUpdate, UserDb};
use crate::error::WeimoResult;
use crate::routers::AppState;

#[derive(Debug, Deserialize)]
pub struct MemoIdsQuery {
    pub tag: Option<String>,
}

pub fn memo_router<U: UserDb + 'static, M: MemoDb + 'static>(state: AppState<U, M>) -> Router {
    Router::new()
        .route("/", post(create_memo))
        .route("/ids", get(get_memo_ids))
        .route("/{id}", get(get_memo).put(update_memo).delete(delete_memo))
        .route("/batch", post(get_memos))
        .with_state(state)
}

async fn get_memo_ids<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    claims: Claims,
    Query(query): Query<MemoIdsQuery>,
) -> WeimoResult<Json<Vec<MemoId>>> {
    let tag = query.tag.unwrap_or_default().replace("|", "/");
    tracing::debug!("收到笔记列表请求: username={}, tag='{}'", claims.sub, tag);
    let user = state.get_user(&claims.sub).await?;
    let ids = state.get_memo_ids(user.username(), &tag).await?;
    tracing::debug!("笔记列表请求成功: {} 条笔记", ids.len());
    Ok(Json(ids))
}

async fn get_memo<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    claims: Claims,
    Path(id): Path<MemoId>,
) -> WeimoResult<Json<Memo>> {
    tracing::debug!("收到笔记请求: username={}, id={}", claims.sub, id);
    let user = state.get_user(&claims.sub).await?;
    let memo = state.get_memo(user.username(), &id).await?;
    tracing::debug!("笔记请求成功");
    Ok(Json(memo))
}

async fn get_memos<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    claims: Claims,
    Json(ids): Json<Vec<MemoId>>,
) -> WeimoResult<Json<Vec<Memo>>> {
    tracing::debug!(
        "收到笔记列表请求: username={}, {} 条笔记",
        claims.sub,
        ids.len()
    );
    let user = state.get_user(&claims.sub).await?;
    let memos = state.get_memos(user.username(), &ids).await?;
    tracing::debug!("笔记列表请求成功: {} 条笔记", memos.len());
    Ok(Json(memos))
}

async fn create_memo<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    claims: Claims,
    Json(info): Json<MemoCreate>,
) -> WeimoResult<Json<MemoId>> {
    tracing::debug!(
        "收到笔记创建请求: username={}, content={}字节",
        claims.sub,
        info.content.len(),
    );
    let user = state.get_user(&claims.sub).await?;
    let memo = state.create_memo(user.username(), info).await?;
    tracing::debug!("笔记创建成功: id={}", memo.id());
    Ok(Json(*memo.id()))
}

async fn update_memo<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    claims: Claims,
    Path(id): Path<MemoId>,
    Json(info): Json<MemoUpdate>,
) -> WeimoResult<Json<MemoId>> {
    tracing::debug!("收到笔记更新请求: username={}, id={}", claims.sub, id);
    let user = state.get_user(&claims.sub).await?;
    let memo = state.update_memo(user.username(), &id, info).await?;
    tracing::debug!("笔记更新成功");
    Ok(Json(*memo.id()))
}

async fn delete_memo<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    claims: Claims,
    Path(id): Path<MemoId>,
) -> WeimoResult<Json<MemoId>> {
    tracing::debug!("收到笔记删除请求: username={}, id={}", claims.sub, id);
    let user = state.get_user(&claims.sub).await?;
    let memo = state.delete_memo(user.username(), &id).await?;
    tracing::debug!("笔记删除成功");
    Ok(Json(*memo.id()))
}
