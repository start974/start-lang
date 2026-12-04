//! Documentation: the markdown (CommonMark) of a `(** … *)` comment, as a tree
//! of blocks and inlines; below `token`, read by the lowering (`pir` → `sir`),
//! kept by `sir`, `kir` and `tir`.
//!
//! `Documentation` is the blocks in order (`block`), a paragraph being
//! inlines (`inline`); `read` builds it from the text (`Documentation::read`).

use crate::printer::{AnnotateDocumentation, DocBuilder, Pretty};
use pretty::RcDoc;

mod block;
mod inline;
mod read;

pub use block::Block;
pub use inline::Inline;

// ============================================================================
// Documentation
// ============================================================================

/// documentation of a definition or a module: its markdown blocks, in order;
/// empty when there is none
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Documentation {
    blocks: Vec<Block>,
}

impl Documentation {
    /// made of `blocks`
    pub fn new(blocks: Vec<Block>) -> Self {
        Self { blocks }
    }

    /// its blocks, in order
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// the lines of its markdown, the blocks separated by a blank line
    pub fn lines(&self) -> Vec<String> {
        self.to_string().lines().map(str::to_string).collect()
    }

    /// without any block
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }
}

/// a paragraph of `lines` (plain text)
impl From<Vec<String>> for Documentation {
    fn from(lines: Vec<String>) -> Self {
        if lines.is_empty() {
            return Self::default();
        }
        let mut inlines = Vec::new();
        for (i, line) in lines.into_iter().enumerate() {
            if i > 0 {
                inlines.push(Inline::SoftBreak);
            }
            inlines.push(Inline::Text(line));
        }
        Self::new(vec![Block::Paragraph(inlines)])
    }
}

// ============================================================================
// Markdown
// ============================================================================

/// written back as markdown, a newline after each block
impl std::fmt::Display for Documentation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, block) in self.blocks.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            writeln!(f, "{block}")?;
        }
        Ok(())
    }
}

// ============================================================================
// Printing
// ============================================================================

/// laid out as a `(** … *)`, one markdown line per line
impl<Builder, Aux> Pretty<Builder, Aux> for Documentation
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        if self.is_empty() {
            RcDoc::text("(***)").annotate_documentation()
        } else {
            RcDoc::text("(** ")
                .annotate_documentation()
                .append(RcDoc::intersperse(
                    self.lines()
                        .into_iter()
                        .map(|line| RcDoc::text(line).annotate_documentation()),
                    RcDoc::hardline(),
                ))
                .append(RcDoc::text(" *)").annotate_documentation())
                .annotate_documentation()
        }
    }
}
