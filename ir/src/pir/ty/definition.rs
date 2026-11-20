use crate::location::{Span, Spanned};
pub use crate::pir::expression::definition::EqDef;
use crate::pir::{Variable, ty};
use crate::token::Token;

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
