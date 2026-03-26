use serde::{Deserialize, Serialize};
use time::{Date, Month};

use crate::data::Memo;
use crate::error::{WeimoError, WeimoResult};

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
}
