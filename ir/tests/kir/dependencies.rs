//! `Dependencies`: the graph of a module in dot

use crate::AnyScope;
use ir::builtin::Type as BuiltinType;
use ir::kir::printer::{Plain, Printer as _};
use ir::kir::{
    Constant, Dependencies, ExprStore as _, Expression, Module, ModuleId, Node, Type,
    TypeStore as _,
};
use ir::location::{SourceId, Span};

fn node<T>(value: T) -> Node<T> {
    Node {
        value,
        span: Span::default(),
    }
}

#[test]
fn dependencies_in_dot() {
    let mut m = Module::new(ModuleId(0), SourceId::File("m".into()));
    let t = m.declare_type(node("T".to_string()));
    m.define_type(t, Type::builtin(node(BuiltinType::Bool)));
    // an expression of the same name and item as the type
    let a = m.declare_expr(node("T".to_string()));
    let b = m.declare_expr(node("b".to_string()));
    let yes = Expression::constant(node(Constant::Bool(true)));
    m.define_expr(
        a,
        Expression::typed(yes, Type::variable(&AnyScope, node(t))),
    );
    m.define_expr(b, Expression::variable(&AnyScope, node(a)));
    assert_eq!(
        Plain.string_of(&Dependencies(&m)),
        "digraph \"m\" {\n  \
           \"t0.0\" [label=\"T@0.0\", color=green];\n  \
           \"e0.0\" [label=\"T@0.0\", color=blue];\n  \
           \"e0.1\" [label=\"b@0.1\", color=blue];\n  \
           \"e0.0\" -> \"t0.0\";\n  \
           \"e0.1\" -> \"e0.0\";\n\
         }"
    );
}
