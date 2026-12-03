//! The text of a `(** … *)` read as markdown (CommonMark, `pulldown-cmark`):
//! the tree of its blocks and inlines (`DocComment::lower`), for the lowering
//! and the formatting.

use ir::sir::{Block, Documentation, Inline};
use pulldown_cmark::{CodeBlockKind, Event, OffsetIter, Parser, Tag};

/// the documentation written `text` between `(**` and `*)`
pub(super) fn documentation(text: &str) -> Documentation {
    let text = dedent(text);
    let mut events = Parser::new(&text).into_offset_iter();
    let mut blocks = Vec::new();
    while let Some((event, range)) = events.next() {
        blocks.push(match event {
            Event::Start(Tag::Paragraph) => Block::Paragraph(inlines(&mut events, &text)),
            Event::Start(Tag::CodeBlock(kind)) => code(kind, &mut events),
            Event::Start(_) => {
                skip(&mut events);
                Block::Raw(text[range].trim_end().to_string())
            }
            Event::End(_)
            | Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => Block::Raw(text[range].trim_end().to_string()),
        });
    }
    Documentation::new(blocks)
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

/// the inlines up to the end of the element they are in
fn inlines(events: &mut OffsetIter<'_>, text: &str) -> Vec<Inline> {
    let mut inlines = Vec::new();
    while let Some((event, range)) = events.next() {
        let inline = match event {
            Event::End(_) => break,
            Event::Text(t) => Inline::Text(t.into_string()),
            Event::Code(c) => Inline::Code(c.into_string()),
            Event::SoftBreak => Inline::SoftBreak,
            Event::HardBreak => Inline::HardBreak,
            Event::Start(Tag::Emphasis) => Inline::Emphasis(self::inlines(events, text)),
            Event::Start(Tag::Strong) => Inline::Strong(self::inlines(events, text)),
            Event::Start(Tag::Link { dest_url, .. }) => Inline::Link {
                content: self::inlines(events, text),
                url: dest_url.into_string(),
            },
            Event::Start(_) => {
                skip(events);
                Inline::Raw(text[range].to_string())
            }
            Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::Rule
            | Event::TaskListMarker(_) => Inline::Raw(text[range].to_string()),
        };
        // a text may come in several events: one text
        match (inlines.last_mut(), inline) {
            (Some(Inline::Text(last)), Inline::Text(next)) => last.push_str(&next),
            (_, inline) => inlines.push(inline),
        }
    }
    inlines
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

    fn text(t: &str) -> Inline {
        Inline::Text(t.into())
    }

    #[test]
    fn nothing_written_no_block() {
        assert!(documentation("").is_empty());
        assert!(documentation("  \n ").is_empty());
    }

    #[test]
    fn a_paragraph_of_lines() {
        assert_eq!(
            documentation(" the answer\n    to everything ").blocks(),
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
            documentation(" `a` is *very* **much** [here](u) ").blocks(),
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
                },
            ])]
        );
    }

    #[test]
    fn a_block_of_code_and_its_language() {
        let doc = documentation(" example:\n  ```startlang\n  #eval a\n  ```\n");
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
    fn other_blocks_as_written() {
        assert_eq!(
            documentation(" # Title\n\n - a\n - b\n").blocks(),
            [Block::Raw("# Title".into()), Block::Raw("- a\n- b".into())]
        );
    }

    #[test]
    fn breaks_and_escapes() {
        // two spaces at the end of a line; an escape splits the text, read as one
        assert_eq!(
            documentation(" a  \n b\\*c").blocks(),
            [Block::Paragraph(vec![
                text("a"),
                Inline::HardBreak,
                text("b*c")
            ])]
        );
    }

    #[test]
    fn other_inlines_as_written() {
        assert_eq!(
            documentation(" ![i](u) <b>x</b>").blocks(),
            [Block::Paragraph(vec![
                Inline::Raw("![i](u)".into()),
                text(" "),
                Inline::Raw("<b>".into()),
                text("x"),
                Inline::Raw("</b>".into()),
            ])]
        );
    }

    #[test]
    fn an_indented_block_of_code_has_no_language() {
        assert_eq!(
            documentation(" a\n  b\n\n      code\n").blocks()[1],
            Block::Code {
                lang: None,
                text: "code".into(),
            }
        );
    }

    #[test]
    fn a_block_without_end_as_written() {
        assert_eq!(documentation(" ---\n").blocks(), [Block::Raw("---".into())]);
    }
}
