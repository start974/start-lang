//! `TypeDef`: a type declared, then defined

use ir::builtin::BuiltinType;
use ir::kir::printer::{In, Plain, Printer};
use ir::kir::{
    Command, Documentation, Documented as _, DocumentedStore, Module, ModuleId, Name, Named as _,
    Node, Type, TypeStore,
};
use ir::location::{SourceId, Span, Spanned as _};

fn node<T>(value: T, start: u32, end: u32) -> Node<T> {
    Node {
        value,
        span: Span::new(start, end),
    }
}

fn nat(start: u32, end: u32) -> Type {
    Type::builtin(node(BuiltinType::Nat, start, end))
}

#[test]
fn a_type_declared_then_defined() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let doc: Documentation = vec!["d".to_string()].into();
    let id = module.declare_type(node("N".to_string(), 0, 1));
    module.set_doc_of(id, doc.clone());
    module.define_type(id, nat(5, 8));
    module.command(Command::define_type(&module, id));
    module.define();

    let n = &module[id];
    assert_eq!((n.id(), id.to_string()), (id, "0.0".to_string()));
    assert_eq!(n.name(), "N");
    assert_eq!((n.doc(), n.span()), (&doc, Span::new(0, 1)));
    assert_eq!(n.ty(), &nat(5, 8));
    let shown = In {
        value: &module,
        names: &module,
    };
    assert_eq!(
        Plain.to_string(&shown),
        "module m@0\n\n(* --- types --- *)\n(** d *)\ntype N@0.0 := nat\n\n(* --- expressions --- *)\n\n(* --- commands --- *)\ndefine N@0.0"
    );
}

#[test]
fn documented_again_the_last_wins() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let id = module.declare_type(node("N".to_string(), 0, 1));
    module.set_doc_of(id, vec!["a".to_string()].into());
    module.set_doc_of(id, vec!["b".to_string()].into());
    assert_eq!(module[id].doc(), &vec!["b".to_string()].into());
}

#[test]
#[should_panic(expected = "a definition defined once")]
fn defined_twice() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let id = module.declare_type(node("N".to_string(), 0, 1));
    module.define_type(id, nat(0, 1));
    module.define_type(id, nat(0, 1));
}

#[test]
#[should_panic(expected = "a definition defined")]
fn read_while_declared_only() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let id = module.declare_type(node("N".to_string(), 0, 1));
    module[id].ty();
}

#[test]
#[should_panic(expected = "a type has a written name")]
fn a_fresh_type() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    module.declare_type(Name::fresh());
}
