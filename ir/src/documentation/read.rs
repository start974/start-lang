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
