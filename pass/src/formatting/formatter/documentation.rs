//! The formatting of a documentation: its blocks of startlang formatted.

use crate::formatting::Formatting;
use crate::lexing::Lexing as _;
use crate::parsing::Parsing as _;
use ir::location::{FileKind, SourceId};
use ir::pir::printer::{PLAIN, Printer as _};
use ir::sir::{Block, Documentation};

// ============================================================================
// Documentation
// ============================================================================

/// `doc` with each block of startlang (no tag, or `startlang`) formatted,
/// without its tag
pub(super) fn documentation(doc: Documentation) -> Documentation {
    Documentation::new(blocks(doc.blocks().to_vec()))
}

/// `blocks`, the blocks of startlang inside a quote or a list too formatted
fn blocks(blocks: Vec<Block>) -> Vec<Block> {
    blocks
        .into_iter()
        .map(|block| match block {
            Block::Code { lang, text } if lang.as_deref().is_none_or(|l| l == "startlang") => {
                Block::Code {
                    lang: None,
                    text: code(&text).unwrap_or(text),
                }
            }
            Block::Quote(inner) => Block::Quote(self::blocks(inner)),
            Block::List {
                start,
                items,
                loose,
            } => Block::List {
                start,
                items: items.into_iter().map(self::blocks).collect(),
                loose,
            },
            block @ (Block::Paragraph(_)
            | Block::Heading { .. }
            | Block::Rule
            | Block::Code { .. }
            | Block::Html(_)
            | Block::Raw(_)) => block,
        })
        .collect()
}

/// `text`, a sandbox, formatted; `None` if it has an error: kept as written
fn code(text: &str) -> Option<String> {
    let tokens = Result::from(text.lex(SourceId::Unknown, FileKind::Sandbox)).ok()?;
    let file = Result::from(tokens.parse()).ok()?;
    Some(format!("{}\n", PLAIN.string_of(&file.format()).trim_end()))
}
