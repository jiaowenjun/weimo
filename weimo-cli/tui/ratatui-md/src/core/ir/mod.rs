mod builder;
mod tag;

pub(crate) use builder::build_document_from_events;
pub(crate) use tag::split_text_into_inlines_with_tags;

use pulldown_cmark::Alignment;

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Document {
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Block {
    Paragraph(Vec<Inline>),
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Quote(Vec<Block>),
    List {
        ordered: bool,
        start: Option<u64>,
        items: Vec<ListItem>,
    },
    Code {
        language: Option<String>,
        text: String,
    },
    Table {
        alignments: Vec<Alignment>,
        header: Vec<TableRow>,
        rows: Vec<TableRow>,
    },
    DefinitionList {
        items: Vec<DefinitionListItem>,
    },
    FootnoteDefinition {
        label: String,
        blocks: Vec<Block>,
    },
    Html {
        text: String,
    },
    Math {
        text: String,
    },
    Rule,
    Metadata {
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ListItem {
    pub marker: Option<char>,
    pub task_checked: Option<bool>,
    pub leading: Vec<Inline>,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DefinitionListItem {
    pub term: Vec<Inline>,
    pub definition: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TableRow {
    pub cells: Vec<TableCell>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TableCell {
    pub inlines: Vec<Inline>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Inline {
    Text(String),
    Tag {
        raw: String,
        path: Vec<String>,
    },
    Code(String),
    Emphasis(Vec<Inline>),
    Strong(Vec<Inline>),
    Strikethrough(Vec<Inline>),
    Subscript(Vec<Inline>),
    Superscript(Vec<Inline>),
    Link {
        dest: String,
        children: Vec<Inline>,
    },
    Image {
        dest: String,
        title: Option<String>,
        alt: Vec<Inline>,
    },
    FootnoteReference(String),
    Math(String),
    Html(String),
    SoftBreak,
    HardBreak,
}
