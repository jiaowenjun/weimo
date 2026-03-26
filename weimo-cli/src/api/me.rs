use anyhow::Result;

use crate::model::User;

use super::client::ApiClient;

impl ApiClient {
    pub async fn get_me(&mut self) -> Result<User> {
        let url = self.url("me")?;
        let res = self.send_authed(|c| c.get(url.clone())).await?;
        Self::parse_json(res).await
    }
}
