//! A file of code: its definitions and its `main`.

use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
use crate::sir::{Definition, definition};
use pretty::RcDoc;

// ============================================================================
// Code
// ============================================================================

/// what a `.scod` holds: definitions, and its `main` if it has one (a second
/// one is an error of the lowering)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Code {
    pub definitions: Vec<Definition>,
    pub main: Option<definition::Main>,
}

// ============================================================================
// Printing
// ============================================================================

/// its definitions, then its `main` with its documentation, one per line
impl<Builder> Pretty<Builder> for Code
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
        let definitions = self.definitions.iter().map(|def| def.pretty(b));
        let main = self.main.iter().map(|main| {
            (main.doc.as_ref())
                .map(|doc| doc.pretty(b).append(Builder::hardline()))
                .unwrap_or_else(Builder::nil)
                .append(main.pretty(b).group())
        });
        RcDoc::intersperse(definitions.chain(main), Builder::hardline())
    }
}
