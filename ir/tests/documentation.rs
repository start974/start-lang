//! `documentation`: written back as markdown, read from its text

use ir::documentation::{Block, Documentation, Inline};
use ir::sir::printer::{PLAIN, Printer as _};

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
                title: None,
            },
        ]),
        Block::Code {
            lang: Some("startlang".into()),
            text: "#eval a\n".into(),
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
            "#eval a",
            "```",
            "",
            "- a list",
        ]
    );
}

#[test]
fn its_blocks_in_order() {
    let blocks = vec![
        Block::Raw("# t".into()),
        Block::Paragraph(vec![Inline::HardBreak]),
    ];
    let doc = Documentation::new(blocks.clone());
    assert_eq!(doc.blocks(), blocks);
    assert_eq!(doc.to_string(), "# t\n\n\\\n\n");
}

#[test]
fn documentation_empty_closed() {
    assert_eq!(PLAIN.string_of(&Documentation::default()), "(***)");
}

#[test]
fn documentation_each_line_on_a_line() {
    let doc = Documentation::from(vec!["a".to_string(), "b".to_string()]);
    assert_eq!(PLAIN.string_of(&doc), "(** a\nb *)");
}

#[test]
fn text_escaped_when_written_back() {
    let doc = Documentation::new(vec![Block::Paragraph(vec![Inline::Text(
        r"a*b_c`d[e]<f\g".into(),
    )])]);
    assert_eq!(doc.lines(), [r"a\*b\_c\`d\[e\]\<f\\g"]);
}

#[test]
fn code_and_link_escaped_when_written_back() {
    let doc = Documentation::new(vec![Block::Paragraph(vec![
        Inline::Code("a`b".into()),
        Inline::Text(" ".into()),
        Inline::Code("`c".into()),
        Inline::Text(" ".into()),
        Inline::Link {
            content: vec![Inline::Text("x*y".into())],
            url: "u(1)".into(),
            title: None,
        },
    ])]);
    assert_eq!(doc.lines(), [r"``a`b`` `` `c `` [x\*y](u\(1\))"]);
}

// ============================================================================
// Reading
// ============================================================================

fn read(text: &str) -> Documentation {
    Documentation::read(text)
}

fn text(t: &str) -> Inline {
    Inline::Text(t.into())
}

#[test]
fn nothing_written_no_block() {
    assert!(read("").is_empty());
    assert!(read("  \n ").is_empty());
}

#[test]
fn a_paragraph_of_lines() {
    assert_eq!(
        read(" the answer\n    to everything ").blocks(),
        [Block::Paragraph(vec![
            text("the answer"),
            Inline::SoftBreak,
            text("to everything"),
        ])]
    );
}

#[test]
fn inlines_read() {
    assert_eq!(
        read(" `a` is *very* **much** [here](u) ").blocks(),
        [Block::Paragraph(vec![
            Inline::Code("a".into()),
            text(" is "),
            Inline::Emphasis(vec![text("very")]),
            text(" "),
            Inline::Strong(vec![text("much")]),
            text(" "),
            Inline::Link {
                content: vec![text("here")],
                url: "u".into(),
                title: None,
            },
        ])]
    );
}

#[test]
fn a_block_of_code_and_its_language() {
    let doc = read(" example:\n  ```startlang\n  #eval a\n  ```\n");
    assert_eq!(
        doc.blocks(),
        [
            Block::Paragraph(vec![text("example:")]),
            Block::Code {
                lang: Some("startlang".into()),
                text: "#eval a\n".into(),
            },
        ]
    );
}

#[test]
fn a_heading_a_quote_a_rule() {
    assert_eq!(
        read(" ## Title *x*\n\n > a\n > b\n\n ---\n").blocks(),
        [
            Block::Heading {
                level: 2,
                inlines: vec![text("Title "), Inline::Emphasis(vec![text("x")])],
            },
            Block::Quote(vec![Block::Paragraph(vec![
                text("a"),
                Inline::SoftBreak,
                text("b"),
            ])]),
            Block::Rule,
        ]
    );
}

#[test]
fn a_tight_list_and_a_loose_ordered_one() {
    assert_eq!(
        read(" - a\n - b\n\n 3. c\n\n 4. d\n").blocks(),
        [
            Block::List {
                start: None,
                items: vec![
                    vec![Block::Paragraph(vec![text("a")])],
                    vec![Block::Paragraph(vec![text("b")])],
                ],
                loose: false,
            },
            Block::List {
                start: Some(3),
                items: vec![
                    vec![Block::Paragraph(vec![text("c")])],
                    vec![Block::Paragraph(vec![text("d")])],
                ],
                loose: true,
            },
        ]
    );
}

#[test]
fn nested_blocks_written_back_as_read() {
    for md in [
        "- a\n  - b\n  - c\n- d",
        "1. a\n\n   ```\n   #eval 1\n   ```\n\n2. b",
        "> a\n>\n> - b\n> - c",
        "# t\n\n---",
        "<div>x</div>",
        "a <b>x</b> ![i](u \"t\") [l](u\\(1\\) \"a\\\"b\")",
    ] {
        assert_eq!(read(md).to_string(), format!("{md}\n"), "{md}");
    }
}

#[test]
fn an_html_block() {
    assert_eq!(
        read(" <div>x</div>\n").blocks(),
        [Block::Html("<div>x</div>".into())]
    );
}

#[test]
fn breaks_and_escapes() {
    // two spaces at the end of a line; an escape splits the text, read as one
    assert_eq!(
        read(" a  \n b\\*c").blocks(),
        [Block::Paragraph(vec![
            text("a"),
            Inline::HardBreak,
            text("b*c")
        ])]
    );
}

#[test]
fn an_image_and_html() {
    assert_eq!(
        read(" ![i](u \"t\") <b>x</b>").blocks(),
        [Block::Paragraph(vec![
            Inline::Image {
                alt: vec![text("i")],
                url: "u".into(),
                title: Some("t".into()),
            },
            text(" "),
            Inline::Html("<b>".into()),
            text("x"),
            Inline::Html("</b>".into()),
        ])]
    );
}

#[test]
fn an_indented_block_of_code_has_no_language() {
    assert_eq!(
        read(" a\n  b\n\n      code\n").blocks()[1],
        Block::Code {
            lang: None,
            text: "code".into(),
        }
    );
}

#[test]
fn a_block_without_end_as_written() {
    assert_eq!(read(" ---\n").blocks(), [Block::Rule]);
}
