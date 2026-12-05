//! `Pretty`: what a node implements to build its annotated document.

use super::DocBuilder;
use pretty::RcDoc;

// ============================================================================
// Pretty
// ============================================================================

/// builds the annotated document of a part of an IR, with the `DocBuilder` of
/// the printer: the text, the spaces and the numbers, as the printer wants
/// them, its annotations the ones of the IR. A node says which builders it
/// builds for: the ones of its annotations (`Builder: DocBuilder<Annot =
/// Ann>`), and, for the nodes that print a use by its name, the ones that
/// carry the names of the program (`Aux = &N`, `DocBuilder::with_aux` gives them)
pub trait Pretty<Builder, Aux = ()>
where
    Builder: DocBuilder<Aux>,
{
    /// the document of `self`, built by `builder`
    fn pretty(&self, builder: &Builder) -> RcDoc<'_, Builder::Annot>;
}
