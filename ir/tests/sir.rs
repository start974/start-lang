//! `sir`: its documentation

use ir::sir::documentation::{Block, Documentation, Inline};

#[test]
fn documentation_display() {
    let doc = Documentation::from(vec![
        "This is line 1.".to_string(),
        "This is line 2.".to_string(),
    ]);
    let expected = "This is line 1.\nThis is line 2.\n";
    assert_eq!(format!("{doc}"), expected);
}

#[test]
fn empty_by_default() {
    assert!(Documentation::default().is_empty());
    assert!(Documentation::from(Vec::new()).is_empty());
    assert!(!Documentation::from(vec!["a".to_string()]).is_empty());
}

#[test]
fn written_back_as_markdown() {
    let doc = Documentation::new(vec![
        Block::Paragraph(vec![
            Inline::Text("see ".into()),
            Inline::Code("a".into()),
            Inline::Text(", ".into()),
            Inline::Emphasis(vec![Inline::Text("very".into())]),
            Inline::Text(" ".into()),
            Inline::Strong(vec![Inline::Text("much".into())]),
            Inline::SoftBreak,
            Inline::Link {
                content: vec![Inline::Text("here".into())],
                url: "https://example.com".into(),
            },
        ]),
        Block::Code {
            lang: Some("startlang".into()),
            text: "#eval a.\n".into(),
        },
        Block::Raw("- a list".into()),
    ]);
    assert_eq!(
        doc.lines(),
        [
            "see `a`, *very* **much**",
            "[here](https://example.com)",
            "",
            "```startlang",
            "#eval a.",
            "```",
            "",
            "- a list",
        ]
    );
}
