//! The text of a `(** … *)` read as markdown (CommonMark, `pulldown-cmark`):
//! the tree of its blocks and inlines (`Documentation::read`), for the
//! lowering and the formatting.

use super::{Block, Documentation, Inline};
use pulldown_cmark::{CodeBlockKind, Event, OffsetIter, Parser, Tag};
use std::ops::Range;

// ============================================================================
// Entry
// ============================================================================

impl Documentation {
    /// the documentation written `text` between `(**` and `*)`
    pub fn read(text: &str) -> Self {
        let text = dedent(text);
        let mut events = Parser::new(&text).into_offset_iter();
        Self::new(blocks(&mut events, &text).0)
    }
}

/// `text` without the indentation of the comment: the first line from its
/// first character, the indentation the other lines share removed
fn dedent(text: &str) -> String {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("").trim_start();
    let rest: Vec<&str> = lines.collect();
    let indent = rest
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    std::iter::once(first)
        .chain(
            rest.iter()
                .map(|line| line.get(indent..).unwrap_or_else(|| line.trim_start())),
        )
        .collect::<Vec<_>>()
        .join("\n")
}

// ============================================================================
// Blocks
// ============================================================================

/// the blocks up to the end of the element they are in, and whether some text
/// was written in it without a paragraph (an item of a tight list)
fn blocks(events: &mut OffsetIter<'_>, text: &str) -> (Vec<Block>, bool) {
    let mut blocks = Vec::new();
    let mut bare = Vec::new();
    while let Some((event, range)) = events.next() {
        let block = match event {
            Event::End(_) => break,
            Event::Start(Tag::Paragraph) => Block::Paragraph(inlines(events, text)),
            Event::Start(Tag::Heading { level, .. }) => Block::Heading {
                level: level as u8,
                inlines: inlines(events, text),
            },
            Event::Start(Tag::BlockQuote(_)) => Block::Quote(self::blocks(events, text).0),
            Event::Start(Tag::List(start)) => list(start, events, text),
            Event::Start(Tag::CodeBlock(kind)) => code(kind, events),
            Event::Rule => Block::Rule,
            Event::Start(Tag::HtmlBlock) => {
                skip(events);
                Block::Html(text[range].trim_end().to_string())
            }
            Event::Start(tag) if !is_inline(&tag) => {
                skip(events);
                Block::Raw(text[range].trim_end().to_string())
            }
            event @ (Event::Start(_)
            | Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::TaskListMarker(_)) => {
                bare.push(inline(event, range, events, text));
                continue;
            }
        };
        flush(&mut bare, &mut blocks);
        blocks.push(block);
    }
    let tight = !bare.is_empty();
    flush(&mut bare, &mut blocks);
    (blocks, tight)
}

/// `bare`, if not empty, as a paragraph after `blocks`
fn flush(bare: &mut Vec<Inline>, blocks: &mut Vec<Block>) {
    if !bare.is_empty() {
        blocks.push(Block::Paragraph(merged(std::mem::take(bare))));
    }
}

/// a list, up to its end
fn list(start: Option<u64>, events: &mut OffsetIter<'_>, text: &str) -> Block {
    let mut items = Vec::new();
    let mut tight = false;
    while let Some((event, _)) = events.next() {
        match event {
            Event::End(_) => break,
            Event::Start(_) => {
                let (item, bare) = blocks(events, text);
                tight |= bare;
                items.push(item);
            }
            Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }
    Block::List {
        start,
        items,
        loose: !tight,
    }
}

/// whether `tag` starts an inline element
fn is_inline(tag: &Tag<'_>) -> bool {
    matches!(
        tag,
        Tag::Emphasis
            | Tag::Strong
            | Tag::Strikethrough
            | Tag::Superscript
            | Tag::Subscript
            | Tag::Link { .. }
            | Tag::Image { .. }
    )
}

/// a block of code, up to its end; its language: the first word after the
/// fence
fn code(kind: CodeBlockKind<'_>, events: &mut OffsetIter<'_>) -> Block {
    let lang = match kind {
        CodeBlockKind::Fenced(info) => info.split_whitespace().next().map(str::to_string),
        CodeBlockKind::Indented => None,
    };
    let mut text = String::new();
    for (event, _) in events.by_ref() {
        match event {
            Event::Text(t) => text.push_str(&t),
            Event::End(_) => break,
            Event::Start(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }
    Block::Code { lang, text }
}

// ============================================================================
// Inlines
// ============================================================================

/// the inlines up to the end of the element they are in
fn inlines(events: &mut OffsetIter<'_>, text: &str) -> Vec<Inline> {
    let mut inlines = Vec::new();
    while let Some((event, range)) = events.next() {
        if matches!(event, Event::End(_)) {
            break;
        }
        inlines.push(inline(event, range, events, text));
    }
    merged(inlines)
}

/// `inlines`, the texts that follow each other being one text (a text may
/// come in several events)
fn merged(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut merged: Vec<Inline> = Vec::new();
    for inline in inlines {
        match (merged.last_mut(), inline) {
            (Some(Inline::Text(last)), Inline::Text(next)) => last.push_str(&next),
            (_, inline) => merged.push(inline),
        }
    }
    merged
}

/// the inline `event` starts or is, read up to its end
fn inline(
    event: Event<'_>,
    range: Range<usize>,
    events: &mut OffsetIter<'_>,
    text: &str,
) -> Inline {
    match event {
        Event::Text(t) => Inline::Text(t.into_string()),
        Event::Code(c) => Inline::Code(c.into_string()),
        Event::SoftBreak => Inline::SoftBreak,
        Event::HardBreak => Inline::HardBreak,
        Event::Start(Tag::Emphasis) => Inline::Emphasis(inlines(events, text)),
        Event::Start(Tag::Strong) => Inline::Strong(inlines(events, text)),
        Event::Start(Tag::Link {
            dest_url, title, ..
        }) => Inline::Link {
            content: inlines(events, text),
            url: dest_url.into_string(),
            title: Some(title.into_string()).filter(|t| !t.is_empty()),
        },
        Event::Start(Tag::Image {
            dest_url, title, ..
        }) => Inline::Image {
            alt: inlines(events, text),
            url: dest_url.into_string(),
            title: Some(title.into_string()).filter(|t| !t.is_empty()),
        },
        Event::InlineHtml(_) => Inline::Html(text[range].to_string()),
        Event::Start(_) => {
            skip(events);
            Inline::Raw(text[range].to_string())
        }
        Event::End(_)
        | Event::InlineMath(_)
        | Event::DisplayMath(_)
        | Event::Html(_)
        | Event::FootnoteReference(_)
        | Event::Rule
        | Event::TaskListMarker(_) => Inline::Raw(text[range].to_string()),
    }
}

// ============================================================================
// Skipping
// ============================================================================

/// the events up to the end of the element just started
fn skip(events: &mut OffsetIter<'_>) {
    let mut depth = 0;
    for (event, _) in events.by_ref() {
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) if depth == 0 => return,
            Event::End(_) => depth -= 1,
            Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
