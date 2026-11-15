use crate::kir::{Constant, ExprId, Names, Node, PrettyIn, Scope, Type, reference};
use crate::location::{Span, Spanned};
use pp::pretty::*;

pub mod constant;
pub mod definition;

// ============================================================================
// Expression
// ============================================================================

/// what an `Expression` is, to match on
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionKind {
    /// use of a definition, resolved by the resolution
    Variable(Node<ExprId>),

    /// constant
    Constant(Constant),

    /// expression restricted to a type: `e : ty`
    Typed { expr: Box<Expression>, ty: Type },

    /// what the resolution could not build, at its span: its error is
    /// reported, the passes after it do not report it again
    Error(Span),
}

/// expression: built by `variable`, `constant`, `typed` or `error` only, so a use is
/// always of a definition of its scope. Its span is the one of its nodes:
/// the parentheses, gone with the lowering, are not in it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression(ExpressionKind);

impl Expression {
    /// a use of the expression definition `var`; panics if `scope` does not
    /// have it (a bug of the caller: ids are made by `kir`)
    pub fn variable<S>(scope: &S, var: Node<ExprId>) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(var.value), "an expression of the scope");
        Expression(ExpressionKind::Variable(var))
    }

    /// the constant `c`
    pub fn constant(c: Constant) -> Self {
        Expression(ExpressionKind::Constant(c))
    }

    /// `expr : ty`
    pub fn typed(expr: Expression, ty: Type) -> Self {
        Expression(ExpressionKind::Typed {
            expr: Box::new(expr),
            ty,
        })
    }

    /// what could not be built at `span`, its error reported
    pub fn error(span: Span) -> Self {
        Expression(ExpressionKind::Error(span))
    }

    /// what it is
    pub fn kind(&self) -> &ExpressionKind {
        &self.0
    }
}

impl PrettyIn for Expression {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        match self.kind() {
            ExpressionKind::Variable(var) => theme.expr_var(&reference(names, var.value)),
            ExpressionKind::Constant(c) => c.pretty(theme),
            // always in parentheses: no precedence to know when they can go
            ExpressionKind::Typed { expr, ty } => theme
                .operator(&"(")
                .append(expr.pretty_in(names, theme))
                .append(Doc::space())
                .append(theme.operator(&":"))
                .append(Doc::space())
                .append(ty.pretty_in(names, theme))
                .append(theme.operator(&")")),
            ExpressionKind::Error(_) => Doc::text("<error>"),
        }
    }
}

impl Spanned for Expression {
    fn span(&self) -> Span {
        match self.kind() {
            ExpressionKind::Variable(var) => var.span(),
            ExpressionKind::Constant(c) => c.span(),
            ExpressionKind::Typed { expr, ty } => expr.span() + ty.span(),
            ExpressionKind::Error(span) => *span,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::BuiltinType;
    use crate::kir::{AnyScope, ExprStore, In, Module, ModuleId};
    use crate::location::SourceId;
    use num_bigint::BigUint;

    fn node<T>(value: T, start: usize, end: usize) -> Node<T> {
        Node {
            value,
            span: Span::new(start, end),
        }
    }

    /// a module defining `x` (by an error)
    fn module() -> (Module, ExprId) {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let x = module.declare_expr(node("x".to_string(), 0, 1));
        module.define_expr(x, Expression::error(Span::new(5, 6)));
        module.define();
        (module, x)
    }

    fn shown(expr: &Expression, names: &Module) -> String {
        In { value: expr, names }.make_string(&Theme::default())
    }

    #[test]
    fn each_kind_built_with_its_span() {
        let (module, x) = module();
        let var = Expression::variable(&AnyScope, node(x, 1, 2));
        assert_eq!(var.kind(), &ExpressionKind::Variable(node(x, 1, 2)));
        assert_eq!(var.span(), Span::new(1, 2));
        assert_eq!(shown(&var, &module), "x@0.0");
        let three = Constant::Number(node(BigUint::from(3u8), 4, 5));
        let c = Expression::constant(three.clone());
        assert_eq!(c.kind(), &ExpressionKind::Constant(three));
        assert_eq!(c.span(), Span::new(4, 5));
        assert_eq!(shown(&c, &module), "3");
        let nat = Type::builtin(node(BuiltinType::Nat, 8, 11));
        let typed = Expression::typed(c.clone(), nat.clone());
        assert_eq!(
            typed.kind(),
            &ExpressionKind::Typed {
                expr: Box::new(c),
                ty: nat
            }
        );
        // from the expression to the type
        assert_eq!(typed.span(), Span::new(4, 11));
        assert_eq!(shown(&typed, &module), "(3 : nat)");
        let error = Expression::error(Span::new(12, 13));
        assert_eq!(error.kind(), &ExpressionKind::Error(Span::new(12, 13)));
        assert_eq!(error.span(), Span::new(12, 13));
        assert_eq!(shown(&error, &module), "<error>");
    }

    #[test]
    #[should_panic(expected = "an expression of the scope")]
    fn a_variable_outside_its_scope() {
        /// a scope without any expression
        struct Empty;

        impl Scope<ExprId> for Empty {
            fn has(&self, _: ExprId) -> bool {
                false
            }
        }

        let (_, x) = module();
        Expression::variable(&Empty, node(x, 0, 1));
    }
}
