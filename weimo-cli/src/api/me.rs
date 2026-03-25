use anyhow::Result;

use crate::model::{Stats, User};

use super::client::ApiClient;

impl ApiClient {
    pub async fn get_me(&mut self) -> Result<User> {
        let url = self.url("me")?;
        let res = self.send_authed(|c| c.get(url.clone())).await?;
        Self::parse_json(res).await
    }

    pub async fn get_stats(&mut self) -> Result<Stats> {
        let url = self.url("me/stats")?;
        let res = self.send_authed(|c| c.get(url.clone())).await?;
        Self::parse_json(res).await
    }
}
