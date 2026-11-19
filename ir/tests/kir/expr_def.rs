//! `ExprDef`: an expression declared, then defined

use crate::AnyScope;
use ir::builtin::BuiltinType;
use ir::kir::printer::{In, Plain, Printer};
use ir::kir::{
    Command, Constant, Documentation, Documented as _, DocumentedStore, ExprStore, Expression,
    Module, ModuleId, Named as _, Node, Type,
};
use ir::location::{SourceId, Span, Spanned as _};
use num_bigint::BigUint;

fn node<T>(value: T, start: u32, end: u32) -> Node<T> {
    Node {
        value,
        span: Span::new(start, end),
    }
}

fn three(start: u32, end: u32) -> Expression {
    Expression::constant(Constant::Number(node(BigUint::from(3u8), start, end)))
}

#[test]
fn an_expression_declared_then_defined() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let doc: Documentation = vec!["d".to_string()].into();
    let id = module.declare_expr(node("a".to_string(), 0, 1));
    module.set_doc_of(id, doc.clone());
    module.type_expr(id, Type::builtin(node(BuiltinType::Nat, 4, 7)));
    module.define_expr(id, three(11, 12));
    module.command(Command::define_expr(&module, id));
    module.define();

    let a = &module[id];
    assert_eq!((a.id(), id.to_string()), (id, "0.0".to_string()));
    assert_eq!(a.name(), "a");
    assert_eq!((a.doc(), a.span()), (&doc, Span::new(0, 1)));
    assert_eq!(a.body(), &three(11, 12));
    let shown = In {
        value: &module,
        names: &module,
    };
    assert_eq!(
        Plain.to_string(&shown),
        "module m@0\n\n(* --- types --- *)\n\n(* --- expressions --- *)\n(** d *)\ndef a@0.0 : nat := 3\n\n(* --- commands --- *)\ndefine a@0.0"
    );
}

#[test]
fn documented_again_the_last_wins() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let id = module.declare_expr(node("a".to_string(), 0, 1));
    module.set_doc_of(id, vec!["x".to_string()].into());
    module.set_doc_of(id, vec!["y".to_string()].into());
    assert_eq!(module[id].doc(), &vec!["y".to_string()].into());
}

#[test]
#[should_panic(expected = "a definition defined once")]
fn defined_twice() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let id = module.declare_expr(node("a".to_string(), 0, 1));
    module.define_expr(id, three(0, 1));
    module.define_expr(id, three(0, 1));
}

#[test]
fn its_id_used_in_a_later_definition() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let a = module.declare_expr(node("a".to_string(), 0, 1));
    module.define_expr(a, three(5, 6));
    let b = module.declare_expr(node("b".to_string(), 7, 8));
    module.define_expr(b, Expression::variable(&AnyScope, node(a, 12, 13)));
    module.define();
    let shown = In {
        value: &module[b],
        names: &module,
    };
    assert_eq!(Plain.to_string(&shown), "def b@0.1 := a@0.0");
}
