use crate::location::SourceId;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::sir::{Command, Definition, Documentation};
use pretty::RcDoc;

// ============================================================================
// File
// ============================================================================

/// what a file holds, by its kind
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// a `.scod`: definitions only
    Code(Vec<Definition>),
    /// a `.snbx`, an input of the TUI: definitions and commands, in source
    /// order
    Sandbox(Vec<Command>),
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

/// the module documentation and a blank line, then its definitions or its
/// commands, one per line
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
        + AnnotateOperator<'x, Builder::Annot>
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
            Content::Code(defs) => {
                RcDoc::intersperse(defs.iter().map(|x| x.pretty(b)), Builder::hardline())
            }
            Content::Sandbox(cmds) => {
                RcDoc::intersperse(cmds.iter().map(|x| x.pretty(b)), Builder::hardline())
            }
        };
        module_doc.append(items)
    }
}
