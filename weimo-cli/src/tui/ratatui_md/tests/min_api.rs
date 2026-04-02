use ratatui_md::{render, render_source};

fn line_to_string(line: &ratatui::text::Line<'_>) -> String {
    line.spans
        .iter()
        .map(|s| s.content.as_ref())
        .collect::<String>()
}

#[test]
fn render_smoke() {
    let md = "# Title\n\n- a\n- b\n";
    let text = render(md);
    assert!(!text.lines.is_empty());
}

#[test]
fn render_code_blocks_are_boxed() {
    let md = "# T\n\n```rust\nlet x = 1;\n```\n\n    indented\n";
    let text = render(md);
    let lines: Vec<String> = text.lines.iter().map(line_to_string).collect();

    let top_borders: Vec<&String> = lines
        .iter()
        .filter(|l| l.starts_with('╭') && l.ends_with('╮'))
        .collect();
    assert!(top_borders.len() >= 2);
    assert!(top_borders[0].contains(" rust "));
    assert!(!top_borders[1].contains(" rust "));

    let bottom_borders: Vec<&String> = lines
        .iter()
        .filter(|l| l.starts_with('╰') && l.ends_with('╯'))
        .collect();
    assert!(bottom_borders.len() >= 2);

    assert!(
        lines
            .iter()
            .any(|l| l.starts_with('│') && l.ends_with('│') && l.contains("let x = 1;"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with('│') && l.ends_with('│') && l.contains("indented"))
    );
}

#[test]
fn render_source_preserves_text() {
    let md = "# Title\nsee `code` and [link](url)\n";
    let lines: Vec<&str> = md.lines().collect();

    let highlighted = render_source(md);
    assert_eq!(highlighted.lines.len(), lines.len());
    for (i, line) in highlighted.lines.iter().enumerate() {
        assert_eq!(line_to_string(line), lines[i]);
    }
}

#[test]
fn heading_attributes_are_treated_as_text() {
    let md = "## Title {#id .class key=value}\n";

    let rendered = render(md);
    assert_eq!(
        line_to_string(rendered.lines.first().unwrap()),
        "## Title {#id .class key=value}"
    );

    let highlighted = render_source(md);
    assert_eq!(
        line_to_string(highlighted.lines.first().unwrap()),
        "## Title {#id .class key=value}"
    );
}
