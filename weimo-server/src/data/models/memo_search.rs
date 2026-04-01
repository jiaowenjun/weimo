use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use time::{Date, Month, OffsetDateTime};

use crate::data::{Memo, MemoId};
use crate::error::{WeimoError, WeimoResult};

pub const DEFAULT_MEMO_SEARCH_PAGE_SIZE: usize = 20;
pub const MAX_MEMO_SEARCH_PAGE_SIZE: usize = 100;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemoSearchQuery {
    pub tag: Option<String>,
    pub created_at: Option<MemoDateFilter>,
    pub text: Option<MemoTextFilter>,
}

impl MemoSearchQuery {
    pub fn validate(&self) -> WeimoResult<()> {
        if let Some(filter) = &self.created_at {
            filter.validate()?;
        }
        Ok(())
    }

    pub fn matches(&self, memo: &Memo) -> bool {
        self.matches_tag(memo) && self.matches_created_at(memo) && self.matches_text(memo)
    }

    fn matches_tag(&self, memo: &Memo) -> bool {
        let Some(tag) = self.tag.as_deref().filter(|tag| !tag.is_empty()) else {
            return true;
        };

        memo.tags().iter().any(|memo_tag| {
            memo_tag == tag
                || memo_tag
                    .strip_prefix(tag)
                    .is_some_and(|suffix| suffix.starts_with('/'))
        })
    }

    fn matches_created_at(&self, memo: &Memo) -> bool {
        let Some(filter) = &self.created_at else {
            return true;
        };

        filter.matches(memo)
    }

    fn matches_text(&self, memo: &Memo) -> bool {
        let Some(text) = &self.text else {
            return true;
        };

        text.matches(memo.content())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemoSearchRequest {
    #[serde(flatten)]
    pub query: MemoSearchQuery,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoSearchHit {
    pub id: MemoId,
    pub created_at_utc: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoSearchSlice {
    pub ids: Vec<MemoId>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
    pub total_count: usize,
}

impl MemoSearchRequest {
    pub fn validate(&self) -> WeimoResult<()> {
        self.query.validate()?;
        if let Some(cursor) = &self.cursor {
            MemoSearchCursor::decode(cursor)?;
        }
        Ok(())
    }

    pub fn resolved_page_size(&self) -> usize {
        self.page_size
            .unwrap_or(DEFAULT_MEMO_SEARCH_PAGE_SIZE)
            .clamp(1, MAX_MEMO_SEARCH_PAGE_SIZE)
    }

    pub fn paginate_hits(&self, hits: Vec<MemoSearchHit>) -> WeimoResult<MemoSearchSlice> {
        let total_count = hits.len();
        let page_size = self.resolved_page_size();
        let start_index = match self.cursor.as_deref() {
            Some(raw_cursor) => {
                let cursor = MemoSearchCursor::decode(raw_cursor)?;
                hits
                    .iter()
                    .position(|hit| cursor.should_include_hit(hit))
                    .unwrap_or(total_count)
            }
            None => 0,
        };
        let page_hits = hits
            .into_iter()
            .skip(start_index)
            .take(page_size)
            .collect::<Vec<_>>();
        let has_more = start_index.saturating_add(page_hits.len()) < total_count;
        let next_cursor = if has_more {
            page_hits
                .last()
                .map(MemoSearchCursor::encode_from_hit)
                .transpose()?
        } else {
            None
        };

        Ok(MemoSearchSlice {
            ids: page_hits.into_iter().map(|hit| hit.id).collect(),
            next_cursor,
            has_more,
            total_count,
        })
    }

    pub fn paginate(&self, memos: Vec<Memo>) -> WeimoResult<MemoSearchPage> {
        let hits = memos.iter().map(MemoSearchHit::from_memo).collect::<Vec<_>>();
        let slice = self.paginate_hits(hits)?;
        let items = memos
            .into_iter()
            .filter(|memo| slice.ids.contains(memo.id()))
            .collect::<Vec<_>>();

        Ok(MemoSearchPage {
            items,
            next_cursor: slice.next_cursor,
            has_more: slice.has_more,
            total_count: slice.total_count,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MemoSearchPage {
    pub items: Vec<Memo>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
    pub total_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct MemoSearchCursorPayload {
    ts_nanos: i128,
    id: MemoId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MemoSearchCursor {
    ts_nanos: i128,
    id: MemoId,
}

impl MemoSearchCursor {
    fn from_hit(hit: &MemoSearchHit) -> Self {
        Self {
            ts_nanos: hit.created_at_utc.unix_timestamp_nanos(),
            id: hit.id,
        }
    }

    fn from_memo(memo: &Memo) -> Self {
        Self::from_hit(&MemoSearchHit::from_memo(memo))
    }

    fn encode_from_hit(hit: &MemoSearchHit) -> WeimoResult<String> {
        Self::from_hit(hit).encode()
    }

    fn encode_from_memo(memo: &Memo) -> WeimoResult<String> {
        Self::from_memo(memo).encode()
    }

    fn encode(&self) -> WeimoResult<String> {
        let payload = MemoSearchCursorPayload {
            ts_nanos: self.ts_nanos,
            id: self.id,
        };
        let bytes = serde_json::to_vec(&payload)
            .map_err(|_| WeimoError::InvalidSearchQuery("非法游标".to_string()))?;
        Ok(URL_SAFE_NO_PAD.encode(bytes))
    }

    fn decode(raw: &str) -> WeimoResult<Self> {
        let bytes = URL_SAFE_NO_PAD
            .decode(raw)
            .map_err(|_| WeimoError::InvalidSearchQuery("非法游标".to_string()))?;
        let payload: MemoSearchCursorPayload = serde_json::from_slice(&bytes)
            .map_err(|_| WeimoError::InvalidSearchQuery("非法游标".to_string()))?;
        Ok(Self {
            ts_nanos: payload.ts_nanos,
            id: payload.id,
        })
    }

    fn should_include(&self, memo: &Memo) -> bool {
        let memo_key = (memo.create_t_utc().unix_timestamp_nanos(), *memo.id());
        memo_key < (self.ts_nanos, self.id)
    }

    fn should_include_hit(&self, hit: &MemoSearchHit) -> bool {
        let memo_key = (hit.created_at_utc.unix_timestamp_nanos(), hit.id);
        memo_key < (self.ts_nanos, self.id)
    }
}

impl MemoSearchHit {
    pub fn from_memo(memo: &Memo) -> Self {
        Self {
            id: *memo.id(),
            created_at_utc: memo.create_t_utc(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum MemoDateFilter {
    Day { year: i32, month: u8, day: u8 },
    Month { year: i32, month: u8 },
    Year { year: i32 },
}

impl MemoDateFilter {
    pub fn validate(&self) -> WeimoResult<()> {
        match self {
            Self::Day { year, month, day } => {
                let month_value = *month;
                let month = Self::parse_month(month_value)?;
                Date::from_calendar_date(*year, month, *day).map_err(|_| {
                    WeimoError::InvalidSearchQuery(format!(
                        "非法日期: {year:04}-{month:02}-{day:02}",
                        month = month_value,
                        day = *day
                    ))
                })?;
            }
            Self::Month { year, month } => {
                let _ = year;
                Self::parse_month(*month)?;
            }
            Self::Year { .. } => {}
        }

        Ok(())
    }

    pub fn matches(&self, memo: &Memo) -> bool {
        let created_at = memo.create_t_utc();

        match self {
            Self::Day { year, month, day } => {
                created_at.year() == *year
                    && u8::from(created_at.month()) == *month
                    && created_at.day() == *day
            }
            Self::Month { year, month } => {
                created_at.year() == *year && u8::from(created_at.month()) == *month
            }
            Self::Year { year } => created_at.year() == *year,
        }
    }

    fn parse_month(month: u8) -> WeimoResult<Month> {
        Month::try_from(month).map_err(|_| {
            WeimoError::InvalidSearchQuery(format!("非法月份: {month}，必须在 1..=12 之间"))
        })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemoTextFilter {
    pub contains: String,
}

impl MemoTextFilter {
    pub fn matches(&self, content: &str) -> bool {
        if self.contains.is_empty() {
            return true;
        }

        content
            .to_lowercase()
            .contains(&self.contains.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_memo(id: u32, ct: &str, tags: &[&str], content: &str) -> Memo {
        let tags = if tags.is_empty() {
            "tags: []".to_string()
        } else {
            let items = tags
                .iter()
                .map(|tag| format!("  - {tag}"))
                .collect::<Vec<_>>()
                .join("\n");
            format!("tags:\n{items}")
        };

        let markdown = format!("---\nid: {id}\nct: {ct}\nmt: {ct}\n{tags}\n---\n\n{content}");

        Memo::parse_markdown(&markdown).expect("测试数据应能解析为 Memo")
    }

    #[test]
    fn test_empty_query_matches_all() {
        let memo = test_memo(1, "2026-03-25T08:00:00Z", &["work/rust"], "Axum Search");
        let query = MemoSearchQuery::default();

        assert!(query.matches(&memo));
        assert!(query.validate().is_ok());
    }

    #[test]
    fn test_day_filter_matches() {
        let memo = test_memo(1, "2026-03-25T08:00:00Z", &["work/rust"], "Axum Search");
        let query = MemoSearchQuery {
            created_at: Some(MemoDateFilter::Day {
                year: 2026,
                month: 3,
                day: 25,
            }),
            ..MemoSearchQuery::default()
        };

        assert!(query.matches(&memo));
    }

    #[test]
    fn test_month_filter_matches() {
        let memo = test_memo(1, "2026-03-25T08:00:00Z", &["work/rust"], "Axum Search");
        let query = MemoSearchQuery {
            created_at: Some(MemoDateFilter::Month {
                year: 2026,
                month: 3,
            }),
            ..MemoSearchQuery::default()
        };

        assert!(query.matches(&memo));
    }

    #[test]
    fn test_year_filter_matches() {
        let memo = test_memo(1, "2026-03-25T08:00:00Z", &["work/rust"], "Axum Search");
        let query = MemoSearchQuery {
            created_at: Some(MemoDateFilter::Year { year: 2026 }),
            ..MemoSearchQuery::default()
        };

        assert!(query.matches(&memo));
    }

    #[test]
    fn test_text_filter_is_case_insensitive() {
        let memo = test_memo(1, "2026-03-25T08:00:00Z", &["work/rust"], "Axum Search");
        let query = MemoSearchQuery {
            text: Some(MemoTextFilter {
                contains: "axum".to_string(),
            }),
            ..MemoSearchQuery::default()
        };

        assert!(query.matches(&memo));
    }

    #[test]
    fn test_combined_filters_use_and() {
        let memo = test_memo(1, "2026-03-25T08:00:00Z", &["work/rust"], "Axum Search");
        let query = MemoSearchQuery {
            tag: Some("work".to_string()),
            created_at: Some(MemoDateFilter::Month {
                year: 2026,
                month: 3,
            }),
            text: Some(MemoTextFilter {
                contains: "missing".to_string(),
            }),
        };

        assert!(!query.matches(&memo));
    }

    #[test]
    fn test_tag_filter_matches_nested_tags() {
        let memo = test_memo(1, "2026-03-25T08:00:00Z", &["work/rust"], "Axum Search");
        let query = MemoSearchQuery {
            tag: Some("work".to_string()),
            ..MemoSearchQuery::default()
        };

        assert!(query.matches(&memo));
    }

    #[test]
    fn test_empty_text_filter_is_ignored() {
        let memo = test_memo(1, "2026-03-25T08:00:00Z", &["work/rust"], "Axum Search");
        let query = MemoSearchQuery {
            text: Some(MemoTextFilter {
                contains: String::new(),
            }),
            ..MemoSearchQuery::default()
        };

        assert!(query.matches(&memo));
    }

    #[test]
    fn test_validate_rejects_invalid_month() {
        let query = MemoSearchQuery {
            created_at: Some(MemoDateFilter::Month {
                year: 2026,
                month: 13,
            }),
            ..MemoSearchQuery::default()
        };

        assert!(matches!(
            query.validate(),
            Err(WeimoError::InvalidSearchQuery(_))
        ));
    }

    #[test]
    fn test_validate_rejects_invalid_day() {
        let query = MemoSearchQuery {
            created_at: Some(MemoDateFilter::Day {
                year: 2026,
                month: 2,
                day: 30,
            }),
            ..MemoSearchQuery::default()
        };

        assert!(matches!(
            query.validate(),
            Err(WeimoError::InvalidSearchQuery(_))
        ));
    }

    #[test]
    fn test_request_clamps_page_size() {
        let request = MemoSearchRequest {
            page_size: Some(MAX_MEMO_SEARCH_PAGE_SIZE + 100),
            ..MemoSearchRequest::default()
        };

        assert_eq!(request.resolved_page_size(), MAX_MEMO_SEARCH_PAGE_SIZE);
    }

    #[test]
    fn test_paginate_uses_cursor() {
        let memos = vec![
            test_memo(4, "2026-03-28T08:00:00Z", &["work"], "latest"),
            test_memo(3, "2026-03-27T08:00:00Z", &["work"], "newer"),
            test_memo(2, "2026-03-26T08:00:00Z", &["work"], "older"),
            test_memo(1, "2026-03-25T08:00:00Z", &["work"], "oldest"),
        ];
        let first_page = MemoSearchRequest {
            page_size: Some(2),
            ..MemoSearchRequest::default()
        }
        .paginate(memos)
        .expect("应能分页");

        assert_eq!(first_page.items.len(), 2);
        assert!(first_page.has_more);

        let second_page = MemoSearchRequest {
            cursor: first_page.next_cursor,
            page_size: Some(2),
            ..MemoSearchRequest::default()
        }
        .paginate(vec![
            test_memo(4, "2026-03-28T08:00:00Z", &["work"], "latest"),
            test_memo(3, "2026-03-27T08:00:00Z", &["work"], "newer"),
            test_memo(2, "2026-03-26T08:00:00Z", &["work"], "older"),
            test_memo(1, "2026-03-25T08:00:00Z", &["work"], "oldest"),
        ])
        .expect("应能拿到下一页");

        assert_eq!(
            second_page
                .items
                .iter()
                .map(|memo| *memo.id())
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert!(!second_page.has_more);
        assert!(second_page.next_cursor.is_none());
    }

    #[test]
    fn test_validate_rejects_invalid_cursor() {
        let request = MemoSearchRequest {
            cursor: Some("not-a-valid-cursor".to_string()),
            ..MemoSearchRequest::default()
        };

        assert!(matches!(
            request.validate(),
            Err(WeimoError::InvalidSearchQuery(_))
        ));
    }
}
