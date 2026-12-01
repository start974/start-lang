//! Documentation: the markdown (CommonMark) of a `(** … *)` comment, as a tree
//! of blocks and inlines; read by the lowering (`pir` → `sir`), kept by `kir`
//! and `tir`.

use crate::printer::DocBuilder;
use crate::sir::printer::{Ann, Pretty};
use pretty::RcDoc;

/// documentation of a definition or a module: its markdown blocks, in order;
/// empty when there is none
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Documentation {
    blocks: Vec<Block>,
}

/// a block of markdown
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    /// a fenced or indented block of code; `lang`: the word after the fence
    /// (`startlang`), `None` without one: startlang too
    Code {
        lang: Option<String>,
        text: String,
    },
    /// any other block (list, heading, quote, …), as written, without the
    /// blank at its end
    Raw(String),
}

/// a piece of markdown inside a block
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    /// `` `code` ``
    Code(String),
    /// `*emphasis*`
    Emphasis(Vec<Inline>),
    /// `**strong**`
    Strong(Vec<Inline>),
    /// `[content](url)`
    Link {
        content: Vec<Inline>,
        url: String,
    },
    /// the end of a line inside a paragraph
    SoftBreak,
    /// a line forced to end: two spaces or `\` at its end
    HardBreak,
    /// any other inline (image, html, …), as written
    Raw(String),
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

/// written back as markdown, a newline after each block
// shortcut: a text is written as is, not escaped (`a\*b` read as `a*b` is
// written `a*b`); escape it once the documentation is printed for reading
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

impl std::fmt::Display for Block {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Block::Paragraph(inlines) => inlines.iter().try_for_each(|i| write!(f, "{i}")),
            Block::Code { lang, text } => {
                let lang = lang.as_deref().unwrap_or("");
                write!(f, "```{lang}\n{}```", text)
            }
            Block::Raw(text) => write!(f, "{text}"),
        }
    }
}

impl std::fmt::Display for Inline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let all = |f: &mut std::fmt::Formatter<'_>, inlines: &[Inline]| {
            inlines.iter().try_for_each(|i| write!(f, "{i}"))
        };
        match self {
            Inline::Text(text) | Inline::Raw(text) => write!(f, "{text}"),
            Inline::Code(code) => write!(f, "`{code}`"),
            Inline::Emphasis(inlines) => {
                write!(f, "*")?;
                all(f, inlines)?;
                write!(f, "*")
            }
            Inline::Strong(inlines) => {
                write!(f, "**")?;
                all(f, inlines)?;
                write!(f, "**")
            }
            Inline::Link { content, url } => {
                write!(f, "[")?;
                all(f, content)?;
                write!(f, "]({url})")
            }
            Inline::SoftBreak => writeln!(f),
            Inline::HardBreak => writeln!(f, "\\"),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

impl Documentation {
    /// `(** markdown *)`, a line of the markdown on a line of its own; `(***)`
    /// when empty; annotated by `ann` (shared with `kir` and `tir`)
    pub fn doc_comment<'a, Annot>(&'a self, ann: Annot) -> RcDoc<'a, Annot>
    where
        Annot: Copy + 'static,
    {
        if self.is_empty() {
            return RcDoc::text("(***)").annotate(ann);
        }
        let lines = self
            .lines()
            .into_iter()
            .map(|line| RcDoc::text(line).annotate(ann));
        RcDoc::text("(** ")
            .annotate(ann)
            .append(RcDoc::intersperse(lines, RcDoc::hardline()))
            .append(RcDoc::text(" *)").annotate(ann))
            .annotate(ann)
    }
}

impl<Builder> Pretty<Builder> for Documentation
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        self.doc_comment(Ann::Documentation)
    }
}
