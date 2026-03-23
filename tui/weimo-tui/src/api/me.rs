use anyhow::Result;

use crate::model::{Stats, User};

use super::client::ApiClient;

impl ApiClient {
    pub fn get_me(&mut self) -> Result<User> {
        let url = self.url("me")?;
        let res = self.send_authed(|c| c.get(url.clone()))?;
        Self::parse_json(res)
    }

    pub fn get_stats(&mut self) -> Result<Stats> {
        let url = self.url("me/stats")?;
        let res = self.send_authed(|c| c.get(url.clone()))?;
        Self::parse_json(res)
    }
}

