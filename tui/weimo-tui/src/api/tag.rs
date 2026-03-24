use anyhow::Result;

use crate::model::TreeMeta;

use super::client::ApiClient;

impl ApiClient {
    pub async fn get_tag_meta(&mut self) -> Result<TreeMeta> {
        let url = self.url("tag/meta")?;
        let res = self.send_authed(|c| c.get(url.clone())).await?;
        Self::parse_json(res).await
    }
}
