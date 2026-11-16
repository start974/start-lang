use crate::location::{Span, Spanned};
use crate::pir::{Variable, operator, ty};
use crate::token::Token;

#[derive(Debug)]
pub struct TypeDefinition {
    pub name: Variable,
    pub eq_def: Token<operator::EqDef>,
    pub ty: ty::Type,
}

impl Spanned for TypeDefinition {
    fn span(&self) -> Span {
        self.name.span() + self.ty.span()
    }
}
