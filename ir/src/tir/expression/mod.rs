use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::tir::{Constant, ExprId, Names, Node, PrettyIn, Type, Typed};
use pp::pretty::*;

pub mod definition;

// ============================================================================
// Expression
// ============================================================================

/// what an `Expression` is, to match on
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionKind {
    /// use of a definition
    Variable(Node<ExprId>),

    /// constant
    Constant(Constant),
}

/// typed expression, with the span of the source it comes from; `e : ty`
/// leaves `e` with the type `ty`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub ty: Type,
    pub span: Span,
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        self.span
    }
}

impl Typed for Expression {
    fn ty(&self) -> &Type {
        &self.ty
    }
}

impl PrettyIn for Expression {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        match &self.kind {
            ExpressionKind::Constant(c) => c.pretty(theme),
            ExpressionKind::Variable(var) => theme.expr_var(&reference(names, var.value)),
        }
    }
}
