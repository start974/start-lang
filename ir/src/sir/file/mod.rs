//! The files of `sir`: a file of code or a sandbox, with its module documentation.

pub mod code;
pub mod sandbox;

pub use code::Code;
pub use sandbox::{Command, Sandbox};

use crate::location::SourceId;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::sir::Documentation;
use crate::sir::printer::Pretty;
use pretty::RcDoc;

// ============================================================================
// File
// ============================================================================

/// what a file holds, by its kind
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Code(Code),
    Sandbox(Sandbox),
}

/// the content of a file, and its module documentation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// where the file comes from
    pub source: SourceId,
    /// the first `(** … *)` of the file, followed by a blank line
    pub module_doc: Option<Documentation>,
    pub content: Content,
}

// ============================================================================
// Printing
// ============================================================================

/// the module documentation and a blank line, then its content
impl<Builder> Pretty<Builder> for File
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateKeyword<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let module_doc = match &self.module_doc {
            Some(doc) => doc
                .pretty(b)
                .append(Builder::hardline())
                .append(Builder::hardline()),
            None => Builder::nil(),
        };
        let items = match &self.content {
            Content::Code(code) => code.pretty(b),
            Content::Sandbox(sandbox) => sandbox.pretty(b),
        };
        module_doc.append(items)
    }
}
