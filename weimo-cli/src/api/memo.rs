use anyhow::Result;

use crate::model::{
    Memo, MemoCreate, MemoDto, MemoId, MemoSearchPage, MemoSearchPageDto, MemoSearchQuery,
};

use super::client::ApiClient;
use super::mapper;

impl ApiClient {
    pub async fn search_memos(
        &mut self,
        query: &MemoSearchQuery,
        cursor: Option<&str>,
        page_size: usize,
    ) -> Result<MemoSearchPage> {
        let url = self.url("memo/search")?;
        let payload = serde_json::json!({
            "tag": query.tag,
            "text": query.text,
            "cursor": cursor,
            "page_size": page_size,
        });
        let res = self
            .send_authed(|c| c.post(url.clone()).json(&payload))
            .await?;
        let dto: MemoSearchPageDto = Self::parse_json(res).await?;
        Ok(MemoSearchPage {
            items: dto
                .items
                .into_iter()
                .map(mapper::memo_from_dto)
                .collect::<Result<Vec<_>>>()?,
            next_cursor: dto.next_cursor,
            has_more: dto.has_more,
            total_count: dto.total_count,
        })
    }

    pub async fn get_memo(&mut self, id: MemoId) -> Result<Memo> {
        let url = self.url(&format!("memo/{}", id))?;
        let res = self.send_authed(|c| c.get(url.clone())).await?;
        let dto: MemoDto = Self::parse_json(res).await?;
        mapper::memo_from_dto(dto)
    }

    #[allow(dead_code)]
    pub async fn get_memos_batch(&mut self, ids: &[MemoId]) -> Result<Vec<Memo>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let url = self.url("memo/batch")?;
        let res = self.send_authed(|c| c.post(url.clone()).json(&ids)).await?;
        let dtos: Vec<MemoDto> = Self::parse_json(res).await?;
        dtos.into_iter()
            .map(mapper::memo_from_dto)
            .collect::<Result<Vec<_>>>()
    }

    pub async fn create_memo(&mut self, info: MemoCreate) -> Result<MemoId> {
        let url = self.url("memo")?;
        let res = self
            .send_authed(|c| c.post(url.clone()).json(&info))
            .await?;
        Self::parse_json(res).await
    }

    pub async fn update_memo(&mut self, id: MemoId, info: MemoCreate) -> Result<MemoId> {
        let url = self.url(&format!("memo/{}", id))?;
        let res = self.send_authed(|c| c.put(url.clone()).json(&info)).await?;
        Self::parse_json(res).await
    }

    pub async fn delete_memo(&mut self, id: MemoId) -> Result<MemoId> {
        let url = self.url(&format!("memo/{}", id))?;
        let res = self.send_authed(|c| c.delete(url.clone())).await?;
        Self::parse_json(res).await
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use url::Url;

    use super::*;
    use crate::model::MemoTextFilter;

    #[test]
    fn search_query_serializes_to_search_endpoint_payload() {
        let client = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        let query = MemoSearchQuery {
            tag: Some("work/rust".to_string()),
            text: Some(MemoTextFilter {
                contains: "axum".to_string(),
            }),
        };

        let url = client.url("memo/search").unwrap();
        let payload = json!({
            "tag": query.tag,
            "text": query.text,
            "cursor": "cursor-token",
            "page_size": 20
        });

        assert_eq!(url.as_str(), "http://localhost:8000/memo/search");
        assert_eq!(
            payload,
            json!({
                "tag": "work/rust",
                "text": { "contains": "axum" },
                "cursor": "cursor-token",
                "page_size": 20
            })
        );
    }
}
