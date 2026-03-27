#[allow(dead_code)]
pub fn next_page_range(
    loaded: usize,
    total: usize,
    page_size: usize,
) -> Option<std::ops::Range<usize>> {
    if page_size == 0 || loaded >= total {
        return None;
    }
    let start = loaded;
    let end = (loaded + page_size).min(total);
    Some(start..end)
}

pub fn memo_page_size(memo_list_rows: u16) -> usize {
    let rows = memo_list_rows as usize;
    let scaled = (rows * 3).div_ceil(2);
    scaled.max(20)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_page_range_handles_boundaries() {
        assert_eq!(next_page_range(0, 0, 20), None);
        assert_eq!(next_page_range(0, 10, 0), None);
        assert_eq!(next_page_range(10, 10, 20), None);
        assert_eq!(next_page_range(11, 10, 20), None);
        assert_eq!(next_page_range(0, 5, 20), Some(0..5));
        assert_eq!(next_page_range(0, 20, 20), Some(0..20));
        assert_eq!(next_page_range(0, 21, 20), Some(0..20));
        assert_eq!(next_page_range(20, 21, 20), Some(20..21));
        assert_eq!(next_page_range(21, 21, 20), None);
    }

    #[test]
    fn memo_page_size_is_min_20_and_scales_by_1_5x() {
        assert_eq!(memo_page_size(0), 20);
        assert_eq!(memo_page_size(1), 20);
        assert_eq!(memo_page_size(13), 20);
        assert_eq!(memo_page_size(14), 21);
        assert_eq!(memo_page_size(19), 29);
        assert_eq!(memo_page_size(20), 30);
        assert_eq!(memo_page_size(21), 32);
    }
}
