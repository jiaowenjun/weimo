use anyhow::{Context, Result, anyhow};
use reqwest::StatusCode;
use reqwest::{Client, Response};
use url::Url;

use crate::application::ApiPort;
use crate::model::{
    Memo, MemoCreate, MemoId, MemoSearchQuery, Stats, Token, TreeMeta, User, UserCreate, UserLogin,
};

pub struct ApiClient {
    pub(super) base_url: Url,
    pub(super) http: Client,
    pub(super) access_token: Option<String>,
    pub(super) refresh_token: Option<String>,
}

impl ApiClient {
    pub fn new(base_url: Url) -> Result<Self> {
        let http = Client::builder().cookie_store(true).build()?;
        Ok(Self {
            base_url,
            http,
            access_token: None,
            refresh_token: None,
        })
    }

    pub fn base_url_string(&self) -> String {
        self.base_url.to_string()
    }

    pub fn set_access_token(&mut self, token: Option<String>) {
        self.access_token = token;
    }

    pub fn set_refresh_token(&mut self, token: Option<String>) {
        self.refresh_token = token;
    }

    pub fn refresh_token(&self) -> Option<&str> {
        self.refresh_token.as_deref()
    }

    pub(super) fn url(&self, path: &str) -> Result<Url> {
        self.base_url
            .join(path)
            .map_err(|e| anyhow!("URL 拼接失败: {}", e))
    }

    pub(super) async fn send_authed<F>(&mut self, build: F) -> Result<Response>
    where
        F: Fn(&Client) -> reqwest::RequestBuilder,
    {
        let mut builder = build(&self.http);
        if let Some(token) = self.access_token.as_deref() {
            builder = builder.bearer_auth(token);
        }

        let res = builder.send().await?;
        if res.status() != StatusCode::UNAUTHORIZED {
            return Ok(res);
        }

        if self.access_token.is_none() {
            return Ok(res);
        }

        let _ = self.refresh().await;

        let mut builder = build(&self.http);
        if let Some(token) = self.access_token.as_deref() {
            builder = builder.bearer_auth(token);
        }
        Ok(builder.send().await?)
    }

    pub(super) async fn parse_json<T: serde::de::DeserializeOwned>(res: Response) -> Result<T> {
        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow!("HTTP {}: {}", status.as_u16(), text));
        }
        res.json().await.context("解析 JSON 失败")
    }
}

#[async_trait::async_trait]
impl ApiPort for ApiClient {
    fn base_url_string(&self) -> String {
        ApiClient::base_url_string(self)
    }

    fn set_access_token(&mut self, token: Option<String>) {
        ApiClient::set_access_token(self, token);
    }

    fn set_refresh_token(&mut self, token: Option<String>) {
        ApiClient::set_refresh_token(self, token);
    }

    fn refresh_token(&self) -> Option<&str> {
        ApiClient::refresh_token(self)
    }

    async fn login(&mut self, info: UserLogin) -> Result<Token> {
        ApiClient::login(self, info).await
    }

    async fn register(&mut self, info: UserCreate) -> Result<User> {
        ApiClient::register(self, info).await
    }

    async fn refresh(&mut self) -> Result<Token> {
        ApiClient::refresh(self).await
    }

    async fn get_me(&mut self) -> Result<User> {
        ApiClient::get_me(self).await
    }

    async fn get_stats(&mut self) -> Result<Stats> {
        ApiClient::get_stats(self).await
    }

    async fn get_tag_meta(&mut self) -> Result<TreeMeta> {
        ApiClient::get_tag_meta(self).await
    }

    async fn get_memo_ids(&mut self, tag: Option<&str>) -> Result<Vec<MemoId>> {
        ApiClient::get_memo_ids(self, tag).await
    }

    async fn search_memo_ids(&mut self, query: &MemoSearchQuery) -> Result<Vec<MemoId>> {
        ApiClient::search_memo_ids(self, query).await
    }

    async fn get_memo(&mut self, id: MemoId) -> Result<Memo> {
        ApiClient::get_memo(self, id).await
    }

    async fn get_memos_batch(&mut self, ids: &[MemoId]) -> Result<Vec<Memo>> {
        ApiClient::get_memos_batch(self, ids).await
    }

    async fn create_memo(&mut self, info: MemoCreate) -> Result<MemoId> {
        ApiClient::create_memo(self, info).await
    }

    async fn update_memo(&mut self, id: MemoId, info: MemoCreate) -> Result<MemoId> {
        ApiClient::update_memo(self, id, info).await
    }

    async fn delete_memo(&mut self, id: MemoId) -> Result<MemoId> {
        ApiClient::delete_memo(self, id).await
    }
}
