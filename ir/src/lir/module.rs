use crate::lir::printer::Pretty;
use crate::lir::{Global, Output};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDecimal,
    AnnotateDefinitionVariable, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, DocBuilder,
};
use pretty::RcDoc;

// ============================================================================
// Module
// ============================================================================

/// the code of a module: its globals in topological order, each one after
/// the globals it uses (of this module or of a previous one); then `main`,
/// the values to get back at the end, in the order of the commands
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub globals: Vec<Global>,
    pub main: Vec<Output>,
}

/// its sections `definitions` and `main`, a blank line between them
impl<Builder> Pretty<Builder> for Module
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let definitions = self.globals.iter().map(|global| global.pretty(b)).fold(
            RcDoc::text("(* --- definitions --- *)").annotate_comment(),
            |doc, item| doc.append(Builder::hardline()).append(item),
        );
        let main = self.main.iter().map(|output| output.pretty(b)).fold(
            RcDoc::text("(* --- main --- *)").annotate_comment(),
            |doc, item| doc.append(Builder::hardline()).append(item),
        );
        definitions
            .append(Builder::hardline())
            .append(Builder::hardline())
            .append(main)
    }
}
