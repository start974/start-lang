use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateExpressionVariable,
    AnnotateNumber, DocBuilder,
};
use crate::tir::printer::Pretty;
use crate::tir::{Constant, ExprId, Names, Node, Type, Typed};
use pretty::RcDoc;

pub mod constant;
pub mod definition;

// ============================================================================
// Expression
// ============================================================================

/// typed expression, its span the one of the source it comes from; `e : ty`
/// leaves `e` with the type `ty`
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    /// use of a definition, of its type
    Variable(Node<ExprId>, Type),

    /// constant, of its builtin type
    Constant(Node<Constant>),
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        match self {
            Expression::Variable(var, _) => var.span(),
            Expression::Constant(c) => c.span(),
        }
    }
}

impl Typed for Expression {
    fn ty(&self) -> Type {
        match self {
            Expression::Variable(_, ty) => *ty,
            Expression::Constant(c) => Type::Builtin(c.value.ty()),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<'n, Program, Builder> Pretty<Builder, &'n Program> for Expression
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let names = *b.aux();
        match self {
            Expression::Variable(var, _) => {
                let name = reference(names, var.value);
                RcDoc::text(name).annotate_expression_variable()
            }
            Expression::Constant(c) => c.value.pretty(b),
        }
    }
}
