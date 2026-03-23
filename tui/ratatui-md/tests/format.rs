#[test]
fn format_formats_table() {
    let md = "| a|bb |\n|:--|--:|\n|1| 2|\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(formatted, "| a | bb |\n| :-- | --: |\n| 1 |  2 |\n");
}

#[test]
fn format_is_idempotent() {
    let md = "\
##Title
>Quote
- [x]todo
1.Item

| a|bb |
|:--|--:|
|1| 2|
";
    let once = ratatui_md::format(md);
    let twice = ratatui_md::format(&once);
    assert_eq!(once, twice);
}

#[test]
fn format_does_not_touch_fenced_code() {
    let md = "```md\n|a|b|\n|--|--|\n```\n\n|a|b|\n|--|--|\n|1|22|\n";
    let formatted = ratatui_md::format(md);

    assert!(formatted.contains("```md\n|a|b|\n|--|--|\n```\n"));
    assert!(formatted.contains("\n| a | b  |\n| --- | --- |\n| 1 | 22 |\n"));
}

#[test]
fn format_preserves_fenced_trailing_spaces() {
    let md = "```md\nline  \n```\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(formatted, md);
}

#[test]
fn format_does_not_format_level1_atx_without_space() {
    let md = "#Title\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(formatted, md);
}

#[test]
fn format_formats_level2_and_up_atx_spacing() {
    let md = "##Title\n###    Title\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(formatted, "## Title\n\n### Title\n");
}

#[test]
fn format_formats_blockquote_spacing() {
    let md = ">Title\n>>    Title\n>\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(formatted, "> Title\n>> Title\n>\n");
}

#[test]
fn format_formats_list_spacing() {
    let md = "-foo\n*    bar\n1.Item\n2)Thing\n---\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(formatted, "- foo\n* bar\n1. Item\n2) Thing\n\n---\n");
}

#[test]
fn format_formats_task_list_spacing() {
    let md = "- [x]foo\n- [ ]    bar\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(formatted, "- [x] foo\n- [ ] bar\n");
}

#[test]
fn format_formats_indented_table() {
    let md = "  |a|b|\n  |--|--|\n  |1|22|\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(
        formatted,
        "  | a | b  |\n  | --- | --- |\n  | 1 | 22 |\n"
    );
}

#[test]
fn format_formats_blockquoted_table() {
    let md = "> |a|b|\n> |--|--|\n> |1|22|\n";
    let formatted = ratatui_md::format(md);
    assert_eq!(
        formatted,
        "> | a | b  |\n> | --- | --- |\n> | 1 | 22 |\n"
    );
}
