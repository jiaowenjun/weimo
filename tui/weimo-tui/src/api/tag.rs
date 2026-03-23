use anyhow::Result;

use crate::model::TreeMeta;

use super::client::ApiClient;

impl ApiClient {
    pub fn get_tag_meta(&mut self) -> Result<TreeMeta> {
        let url = self.url("tag/meta")?;
        let res = self.send_authed(|c| c.get(url.clone()))?;
        Self::parse_json(res)
    }
}

