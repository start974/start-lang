//! The expressions of `kir`: a literal or a use of a definition.

use crate::kir::printer::Pretty;
use crate::kir::{ExprId, Literal, Names, Node, Scope, Type, reference};
use crate::location::{Span, Spanned};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateError, AnnotateExpressionVariable,
    AnnotateNumber, AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use pretty::RcDoc;

pub mod definition;
pub mod literal;

// ============================================================================
// Expression
// ============================================================================

/// expression: built by `variable`, `literal`, `typed` or `error`, so a use is
/// always of a definition of its scope. Its span is the one of its nodes:
/// the parentheses, gone with the lowering, are not in it
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    /// use of a definition, resolved by the resolution
    Variable(Node<ExprId>),

    /// literal
    Literal(Node<Literal>),

    /// expression restricted to a type: `e : ty`
    Typed { expr: Box<Expression>, ty: Type },

    /// what the resolution could not build, at its span: its error is
    /// reported, the passes after it do not report it again
    Error(Span),
}

impl Expression {
    /// a use of the expression definition `var`; panics if `scope` does not
    /// have it (a bug of the caller: ids are made by `kir`)
    pub fn variable<S>(scope: &S, var: Node<ExprId>) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(var.value), "an expression of the scope");
        Expression::Variable(var)
    }

    /// the literal `c`
    pub fn literal(c: Node<Literal>) -> Self {
        Expression::Literal(c)
    }

    /// `expr : ty`
    pub fn typed(expr: Expression, ty: Type) -> Self {
        Expression::Typed {
            expr: Box::new(expr),
            ty,
        }
    }

    /// what could not be built at `span`, its error reported
    pub fn error(span: Span) -> Self {
        Expression::Error(span)
    }
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        match self {
            Expression::Variable(var) => var.span(),
            Expression::Literal(c) => c.span(),
            Expression::Typed { expr, ty } => expr.span() + ty.span(),
            Expression::Error(span) => *span,
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

/// `e : T` always between parentheses: no precedence to know when they can go
impl<'n, Program, Builder> Pretty<Builder, &'n Program> for Expression
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateError<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let names = *b.aux();
        match self {
            Expression::Variable(var) => {
                RcDoc::text(reference(names, var.value)).annotate_expression_variable()
            }
            Expression::Literal(c) => c.value.pretty(b),
            Expression::Typed { expr, ty } => RcDoc::text("(")
                .annotate_symbol()
                .append(expr.pretty(b))
                .append(Builder::space())
                .append(RcDoc::text(":").annotate_symbol())
                .append(Builder::space())
                .append(ty.pretty(b))
                .append(RcDoc::text(")").annotate_symbol()),
            Expression::Error(_) => RcDoc::text("<error>").annotate_error(),
        }
    }
}
