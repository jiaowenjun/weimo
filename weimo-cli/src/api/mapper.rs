use anyhow::Result;
use chrono::TimeZone;

use crate::model::{Memo, MemoDto};

pub(super) fn memo_from_dto(dto: MemoDto) -> Result<Memo> {
    Ok(Memo {
        id: dto.id,
        ct: format_utc_array(dto.ct_utc).unwrap_or_default(),
        mt: format_utc_array(dto.mt_utc).unwrap_or_default(),
        tags: dto.tags,
        content: dto.content,
    })
}

fn format_utc_array(arr: [i32; 9]) -> Option<String> {
    let year = arr[0];
    let ordinal = u32::try_from(arr[1]).ok()?;
    let hour = u32::try_from(arr[2]).ok()?;
    let minute = u32::try_from(arr[3]).ok()?;
    let second = u32::try_from(arr[4]).ok()?;
    let nanos = u32::try_from(arr[5]).ok()?;
    let off_h = arr[6];
    let off_m = arr[7];
    let off_s = arr[8];

    let date = chrono::NaiveDate::from_yo_opt(year, ordinal)?;
    let time = chrono::NaiveTime::from_hms_nano_opt(hour, minute, second.min(59), nanos)?;
    let naive = chrono::NaiveDateTime::new(date, time);
    let offset_seconds = off_h * 3600 + off_m * 60 + off_s;
    let fixed = chrono::FixedOffset::east_opt(offset_seconds)?;
    let local = fixed.from_local_datetime(&naive).single()?;
    let utc = local.with_timezone(&chrono::Utc);
    Some(utc.format("%Y-%m-%d %H:%M").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_utc_array_formats_utc_time() {
        let arr = [2026, 1, 0, 0, 0, 0, 0, 0, 0];
        let out = format_utc_array(arr).unwrap();
        assert!(out.starts_with("2026-01-01 "));
    }

    #[test]
    fn format_utc_array_applies_offset_and_converts_to_utc() {
        let arr = [2026, 1, 8, 0, 0, 0, 8, 0, 0];
        let out = format_utc_array(arr).unwrap();
        assert!(out.ends_with("00:00"));
    }

    #[test]
    fn format_utc_array_returns_none_on_invalid_date() {
        let arr = [2026, 999, 0, 0, 0, 0, 0, 0, 0];
        assert!(format_utc_array(arr).is_none());
    }

    #[test]
    fn format_utc_array_returns_none_on_invalid_time() {
        let arr = [2026, 1, 99, 0, 0, 0, 0, 0, 0];
        assert!(format_utc_array(arr).is_none());
    }

    #[test]
    fn memo_from_dto_defaults_time_to_empty_on_invalid_arrays() {
        let dto = MemoDto {
            id: 1,
            ct_utc: [0; 9],
            mt_utc: [0; 9],
            tags: vec!["a".to_string()],
            content: "hi".to_string(),
        };
        let memo = memo_from_dto(dto).unwrap();
        assert_eq!(memo.ct, "");
        assert_eq!(memo.mt, "");
    }
}
