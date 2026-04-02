pub(crate) fn compute_line_layout(source: &str) -> (Vec<usize>, Vec<usize>) {
    let bytes = source.as_bytes();
    let mut starts = vec![0usize];
    let mut lengths = Vec::new();
    let mut last = 0usize;

    for (i, &b) in bytes.iter().enumerate() {
        if b != b'\n' {
            continue;
        }
        let mut end = i;
        if end > last && bytes[end - 1] == b'\r' {
            end -= 1;
        }
        lengths.push(end.saturating_sub(last));
        starts.push(i + 1);
        last = i + 1;
    }

    let mut end = bytes.len();
    if end > last && bytes[end - 1] == b'\r' {
        end -= 1;
    }
    lengths.push(end.saturating_sub(last));

    let displayed_lines = source.lines().count();
    starts.truncate(displayed_lines);
    lengths.truncate(displayed_lines);
    (starts, lengths)
}

pub(crate) fn line_index_for_offset(line_starts: &[usize], offset: usize) -> usize {
    line_starts
        .partition_point(|&s| s <= offset)
        .saturating_sub(1)
        .min(line_starts.len().saturating_sub(1))
}
