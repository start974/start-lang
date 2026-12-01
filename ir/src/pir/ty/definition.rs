use crate::location::{Span, Spanned};
pub use crate::pir::expression::definition::EqDef;
use crate::pir::printer::{Ann, Pretty, name, node};
use crate::pir::{Variable, ty};
use crate::printer::DocBuilder;
use crate::token::Token;
use pretty::RcDoc;

#[derive(Debug)]
pub struct TypeDefinition {
    pub name: Variable,
    pub eq_def: Token<EqDef>,
    pub ty: ty::Type,
}

impl Spanned for TypeDefinition {
    fn span(&self) -> Span {
        self.name.span() + self.ty.span()
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for TypeDefinition
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        name(&self.name, Ann::TypeVariable)
            .append(Builder::space())
            .append(node(b, &self.eq_def))
            .append(
                Builder::softline()
                    .append(self.ty.pretty(b).group())
                    .nest(2),
            )
    }
}
