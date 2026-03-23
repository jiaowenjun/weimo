use anyhow::Result;

use crate::model::{Memo, MemoCreate, MemoDto, MemoId};

use super::client::ApiClient;
use super::mapper;

impl ApiClient {
    pub fn get_memo_ids(&mut self, tag: Option<&str>) -> Result<Vec<MemoId>> {
        let mut url = self.url("memo/ids")?;
        if let Some(tag) = tag {
            let tag = tag.replace('/', "|");
            url.query_pairs_mut().append_pair("tag", &tag);
        }
        let res = self.send_authed(|c| c.get(url.clone()))?;
        let mut ids: Vec<MemoId> = Self::parse_json(res)?;
        ids.sort_by(|a, b| b.cmp(a));
        Ok(ids)
    }

    pub fn get_memo(&mut self, id: MemoId) -> Result<Memo> {
        let url = self.url(&format!("memo/{}", id))?;
        let res = self.send_authed(|c| c.get(url.clone()))?;
        let dto: MemoDto = Self::parse_json(res)?;
        mapper::memo_from_dto(dto)
    }

    pub fn get_memos_batch(&mut self, ids: &[MemoId]) -> Result<Vec<Memo>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let url = self.url("memo/batch")?;
        let res = self.send_authed(|c| c.post(url.clone()).json(&ids))?;
        let dtos: Vec<MemoDto> = Self::parse_json(res)?;
        dtos.into_iter()
            .map(mapper::memo_from_dto)
            .collect::<Result<Vec<_>>>()
    }

    pub fn create_memo(&mut self, info: MemoCreate) -> Result<MemoId> {
        let url = self.url("memo")?;
        let res = self.send_authed(|c| c.post(url.clone()).json(&info))?;
        Self::parse_json(res)
    }

    pub fn update_memo(&mut self, id: MemoId, info: MemoCreate) -> Result<MemoId> {
        let url = self.url(&format!("memo/{}", id))?;
        let res = self.send_authed(|c| c.put(url.clone()).json(&info))?;
        Self::parse_json(res)
    }

    pub fn delete_memo(&mut self, id: MemoId) -> Result<MemoId> {
        let url = self.url(&format!("memo/{}", id))?;
        let res = self.send_authed(|c| c.delete(url.clone()))?;
        Self::parse_json(res)
    }
}
