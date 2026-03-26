use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use crate::data::{Claims, Memo, MemoCreate, MemoDb, MemoId, MemoSearchQuery, MemoUpdate, UserDb};
use crate::error::WeimoResult;
use crate::routers::AppState;

pub fn memo_router<U: UserDb + 'static, M: MemoDb + 'static>(state: AppState<U, M>) -> Router {
    Router::new()
        .route("/", post(create_memo))
        .route("/ids", get(get_memo_ids))
        .route("/search", post(search_memo_ids))
        .route("/{id}", get(get_memo).put(update_memo).delete(delete_memo))
        .route("/batch", post(get_memos))
        .with_state(state)
}

#[derive(Debug, Default, Deserialize)]
struct MemoIdsQuery {
    tag: Option<String>,
}

async fn get_memo_ids<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    claims: Claims,
    Query(params): Query<MemoIdsQuery>,
) -> WeimoResult<Json<Vec<MemoId>>> {
    let query = MemoSearchQuery {
        tag: params
            .tag
            .map(|tag| tag.replace('|', "/"))
            .filter(|tag| !tag.is_empty()),
        ..MemoSearchQuery::default()
    };
    tracing::debug!(
        "收到兼容笔记ID请求: username={}, query={:?}",
        claims.sub,
        query
    );
    let user = state.get_user(&claims.sub).await?;
    let ids = state.search_memo_ids(user.username(), &query).await?;
    tracing::debug!("兼容笔记ID请求成功: {} 条笔记", ids.len());
    Ok(Json(ids))
}

async fn search_memo_ids<U: UserDb, M: MemoDb>(
    State(state): State<AppState<U, M>>,
    claims: Claims,
    Json(query): Json<MemoSearchQuery>,
) -> WeimoResult<Json<Vec<MemoId>>> {
    tracing::debug!(
        "收到笔记搜索请求: username={}, query={:?}",
        claims.sub,
        query
    );
    let user = state.get_user(&claims.sub).await?;
    let ids = state.search_memo_ids(user.username(), &query).await?;
    tracing::debug!("笔记搜索成功: {} 条笔记", ids.len());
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataManager, MdDb, MemoTextFilter, UserCreate};
    use crate::error::WeimoError;
    use time::OffsetDateTime;

    async fn setup_state() -> AppState<crate::data::JsonUsers, crate::data::MdMemos> {
        let temp_dir = tempfile::tempdir().expect("应能创建临时目录");
        let mut db = MdDb::new(temp_dir.path()).await;

        db.create_user(UserCreate {
            username: "test_user".to_string(),
            password: "hashed_password".to_string(),
            nickname: Some("Tester".to_string()),
        })
        .await
        .unwrap();

        db.create_memo(
            "test_user",
            MemoCreate {
                content: "Axum search memo".to_string(),
                tags: vec!["work/rust".to_string()],
            },
            1,
        )
        .await
        .unwrap();
        db.create_memo(
            "test_user",
            MemoCreate {
                content: "Tower memo".to_string(),
                tags: vec!["work/go".to_string()],
            },
            2,
        )
        .await
        .unwrap();

        let manager = DataManager::new(db).await.unwrap();
        let state = AppState::new(manager);

        Box::leak(Box::new(temp_dir));
        state
    }

    fn test_claims() -> Claims {
        Claims {
            sub: "test_user".to_string(),
            exp: OffsetDateTime::now_utc().unix_timestamp() + 3600,
        }
    }

    #[tokio::test]
    async fn test_get_memo_ids_compat_without_tag_returns_all_ids() {
        let state = setup_state().await;

        let Json(ids) = get_memo_ids(State(state), test_claims(), Query(MemoIdsQuery::default()))
            .await
            .unwrap();

        assert_eq!(ids, vec![2, 1]);
    }

    #[tokio::test]
    async fn test_get_memo_ids_compat_converts_pipe_tag_separator() {
        let state = setup_state().await;

        let Json(ids) = get_memo_ids(
            State(state),
            test_claims(),
            Query(MemoIdsQuery {
                tag: Some("work|rust".to_string()),
            }),
        )
        .await
        .unwrap();

        assert_eq!(ids, vec![1]);
    }

    #[tokio::test]
    async fn test_search_memo_ids_returns_matching_ids() {
        let state = setup_state().await;

        let Json(ids) = search_memo_ids(
            State(state),
            test_claims(),
            Json(MemoSearchQuery {
                tag: Some("work/rust".to_string()),
                text: Some(MemoTextFilter {
                    contains: "axum".to_string(),
                }),
                ..MemoSearchQuery::default()
            }),
        )
        .await
        .unwrap();

        assert_eq!(ids, vec![1]);
    }

    #[tokio::test]
    async fn test_search_memo_ids_rejects_invalid_query() {
        let state = setup_state().await;

        let result = search_memo_ids(
            State(state),
            test_claims(),
            Json(MemoSearchQuery {
                created_at: Some(crate::data::MemoDateFilter::Month {
                    year: 2026,
                    month: 13,
                }),
                ..MemoSearchQuery::default()
            }),
        )
        .await;

        assert!(matches!(result, Err(WeimoError::InvalidSearchQuery(_))));
    }
}
