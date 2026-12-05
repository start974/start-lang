//! `Command`: built in its scope

use crate::AnyScope;
use ir::kir::{
    Command, CommandKind, ExprId, ExprStore as _, Module, ModuleId, Node, Scope, TypeId,
    TypeStore as _,
};
use ir::location::{SourceId, Span};
use ir::sir;

fn node<T>(value: T) -> Node<T> {
    Node {
        value,
        span: Span::new(5, 6),
    }
}

/// the type `T` and the expression `x` of a module
fn ids() -> (TypeId, ExprId) {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let t = module.declare_type(node("T".to_string()));
    let x = module.declare_expr(node("x".to_string()));
    (t, x)
}

/// a scope without any definition
struct Empty;

impl Scope<ExprId> for Empty {
    fn has(&self, _: ExprId) -> bool {
        false
    }
}

impl Scope<TypeId> for Empty {
    fn has(&self, _: TypeId) -> bool {
        false
    }
}

/// `Help x.`, lowered
fn help() -> sir::Command {
    sir::Command::Query(sir::Query::Help(node("x".to_string())))
}

#[test]
fn each_command_built() {
    let (t, x) = ids();
    let cases = [
        (Command::eval(&AnyScope, x), CommandKind::Eval(x)),
        (Command::type_of(&AnyScope, x), CommandKind::TypeOf(x)),
        (
            Command::help_type(&AnyScope, node(t)),
            CommandKind::HelpType(node(t)),
        ),
        (
            Command::help_expr(&AnyScope, node(x)),
            CommandKind::HelpExpr(node(x)),
        ),
        (
            Command::define_type(&AnyScope, t),
            CommandKind::DefineType(t),
        ),
        (
            Command::define_expr(&AnyScope, x),
            CommandKind::DefineExpr(x),
        ),
        (
            Command::left_out(help()),
            CommandKind::LeftOut(Box::new(help())),
        ),
    ];
    for (cmd, kind) in cases {
        assert_eq!(cmd.kind(), &kind);
    }
}

#[test]
#[should_panic(expected = "a type of the scope")]
fn a_define_of_a_type_outside_its_scope() {
    let (t, _) = ids();
    Command::define_type(&Empty, t);
}

#[test]
#[should_panic(expected = "an expression of the scope")]
fn a_define_of_an_expression_outside_its_scope() {
    let (_, x) = ids();
    Command::define_expr(&Empty, x);
}

#[test]
#[should_panic(expected = "an expression of the scope")]
fn an_eval_outside_its_scope() {
    let (_, x) = ids();
    Command::eval(&Empty, x);
}

#[test]
#[should_panic(expected = "an expression of the scope")]
fn a_type_of_outside_its_scope() {
    let (_, x) = ids();
    Command::type_of(&Empty, x);
}

#[test]
#[should_panic(expected = "a type of the scope")]
fn a_help_on_a_type_outside_its_scope() {
    let (t, _) = ids();
    Command::help_type(&Empty, node(t));
}

#[test]
#[should_panic(expected = "an expression of the scope")]
fn a_help_on_an_expression_outside_its_scope() {
    let (_, x) = ids();
    Command::help_expr(&Empty, node(x));
}
