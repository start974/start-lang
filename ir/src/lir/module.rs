//! A module of `lir`: its globals and its entry.

use crate::lir::printer::Pretty;
use crate::lir::{Global, Output};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDecimal,
    AnnotateDefinitionVariable, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, DocBuilder,
};
use pretty::RcDoc;

// ============================================================================
// Module
// ============================================================================

/// the code of a module: its globals in topological order, each one after
/// the globals it uses (of this module or of a previous one); then its entry
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub globals: Vec<Global>,
    pub entry: Entry,
}

// ============================================================================
// Entry
// ============================================================================

/// what a module gives back: the values of the `Eval`s of a sandbox, in the
/// order of the commands; or the value of the `main` of a file of code, not
/// a global
#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    Evals(Vec<Output>),
    Main(Output),
}

impl Entry {
    /// the values to get back, in order
    pub fn outputs(&self) -> &[Output] {
        match self {
            Entry::Evals(outputs) => outputs,
            Entry::Main(output) => std::slice::from_ref(output),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

/// its sections `definitions` and `evals` or `main`, a blank line between them
impl<Builder> Pretty<Builder> for Module
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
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
        let section = match self.entry {
            Entry::Evals(_) => "(* --- evals --- *)",
            Entry::Main(_) => "(* --- main --- *)",
        };
        let main = self
            .entry
            .outputs()
            .iter()
            .map(|output| output.pretty(b))
            .fold(RcDoc::text(section).annotate_comment(), |doc, item| {
                doc.append(Builder::hardline()).append(item)
            });
        definitions
            .append(Builder::hardline())
            .append(Builder::hardline())
            .append(main)
    }
}
