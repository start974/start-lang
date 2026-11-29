//! `Expression`: each kind, built in its scope

use crate::AnyScope;
use ir::builtin::{Type as BuiltinType, Unsigned};
use ir::kir::printer::{In, Plain, Printer};
use ir::kir::{
    Constant, ExprId, ExprStore, Expression, ExpressionKind, Module, ModuleId, Node, Scope, Type,
};
use ir::location::{SourceId, Span, Spanned as _};
use num_bigint::BigUint;

fn node<T>(value: T, start: u32, end: u32) -> Node<T> {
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
    Plain.string_of(&In { value: expr, names })
}

#[test]
fn each_kind_built_with_its_span() {
    let (module, x) = module();
    let var = Expression::variable(&AnyScope, node(x, 1, 2));
    assert_eq!(var.kind(), &ExpressionKind::Variable(node(x, 1, 2)));
    assert_eq!(var.span(), Span::new(1, 2));
    assert_eq!(shown(&var, &module), "x@0.0");
    let three = node(Constant::Number(BigUint::from(3u8), None), 4, 5);
    let c = Expression::constant(three.clone());
    assert_eq!(c.kind(), &ExpressionKind::Constant(three));
    assert_eq!(c.span(), Span::new(4, 5));
    assert_eq!(shown(&c, &module), "3");
    let unsigned = Type::builtin(node(BuiltinType::Unsigned(Unsigned::U8), 8, 11));
    let typed = Expression::typed(c.clone(), unsigned.clone());
    assert_eq!(
        typed.kind(),
        &ExpressionKind::Typed {
            expr: Box::new(c),
            ty: unsigned
        }
    );
    // from the expression to the type
    assert_eq!(typed.span(), Span::new(4, 11));
    assert_eq!(shown(&typed, &module), "(3 : u8)");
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
