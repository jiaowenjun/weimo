use anyhow::Result;
use reqwest::header::{COOKIE, HeaderMap, HeaderValue, SET_COOKIE};

use crate::model::{Token, User, UserCreate, UserLogin};

use super::client::ApiClient;

impl ApiClient {
    pub async fn register(&mut self, info: UserCreate) -> Result<User> {
        let url = self.url("auth/register")?;
        let res = self.http.post(url).json(&info).send().await?;
        Self::parse_json(res).await
    }

    pub async fn login(&mut self, info: UserLogin) -> Result<Token> {
        let url = self.url("auth/login")?;
        let res = self.http.post(url).json(&info).send().await?;
        if let Some(t) = extract_refresh_token(&res) {
            self.refresh_token = Some(t);
        }
        let token: Token = Self::parse_json(res).await?;
        self.access_token = Some(token.token.clone());
        Ok(token)
    }

    pub async fn refresh(&mut self) -> Result<Token> {
        let url = self.url("auth/refresh")?;
        let mut req = self.http.post(url);
        if let Some(token) = self.refresh_token.as_deref() {
            req = req.header(COOKIE, format!("refresh_token={}", token));
        }
        let res = req.send().await?;
        let token: Token = Self::parse_json(res).await?;
        self.access_token = Some(token.token.clone());
        Ok(token)
    }
}

fn extract_refresh_token(res: &reqwest::Response) -> Option<String> {
    extract_refresh_token_from_headers(res.headers())
}

fn extract_refresh_token_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(SET_COOKIE)
        .iter()
        .find_map(parse_refresh_token_cookie)
}

fn parse_refresh_token_cookie(v: &HeaderValue) -> Option<String> {
    let s = v.to_str().ok()?;
    let s = s.strip_prefix("refresh_token=")?;
    let token = s.split(';').next()?.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

#[cfg(test)]
mod tests {
    use reqwest::header::SET_COOKIE;

    use super::*;

    #[test]
    fn parse_refresh_token_cookie_accepts_simple_cookie() {
        let v = HeaderValue::from_static("refresh_token=abc");
        assert_eq!(parse_refresh_token_cookie(&v).as_deref(), Some("abc"));
    }

    #[test]
    fn parse_refresh_token_cookie_accepts_cookie_with_attributes() {
        let v = HeaderValue::from_static("refresh_token=abc; Path=/; HttpOnly");
        assert_eq!(parse_refresh_token_cookie(&v).as_deref(), Some("abc"));
    }

    #[test]
    fn parse_refresh_token_cookie_rejects_empty_token() {
        let v = HeaderValue::from_static("refresh_token= ; Path=/");
        assert!(parse_refresh_token_cookie(&v).is_none());
    }

    #[test]
    fn parse_refresh_token_cookie_rejects_other_cookies() {
        let v = HeaderValue::from_static("session=abc; Path=/");
        assert!(parse_refresh_token_cookie(&v).is_none());
    }

    #[test]
    fn extract_refresh_token_from_headers_picks_refresh_token() {
        let mut headers = HeaderMap::new();
        headers.append(SET_COOKIE, HeaderValue::from_static("session=abc; Path=/"));
        headers.append(
            SET_COOKIE,
            HeaderValue::from_static("refresh_token=rt; Path=/; HttpOnly"),
        );
        headers.append(SET_COOKIE, HeaderValue::from_static("other=zzz; Path=/"));

        assert_eq!(
            extract_refresh_token_from_headers(&headers).as_deref(),
            Some("rt")
        );
    }
}
