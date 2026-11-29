//! `TypeDef`: a type declared, then defined

use ir::builtin::{Integer, Type as BuiltinType, Unsigned};
use ir::kir::TypeHelp;
use ir::kir::printer::{In, Plain, Printer};
use ir::kir::{
    Command, Documentation, Documented as _, DocumentedStore, Module, ModuleId, Name, Named as _,
    Node, Type, TypeStore,
};
use ir::location::SpannedSet as _;
use ir::location::{SourceId, Span, Spanned as _};

fn node<T>(value: T, start: u32, end: u32) -> Node<T> {
    Node {
        value,
        span: Span::new(start, end),
    }
}

fn unsigned(start: u32, end: u32) -> Type {
    Type::builtin(node(
        BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
        start,
        end,
    ))
}

#[test]
fn a_type_declared_then_defined() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let doc: Documentation = vec!["d".to_string()].into();
    let id = module.declare_type(node("N".to_string(), 0, 1));
    module.set_doc_of(id, doc.clone());
    module.define_type(id, unsigned(5, 8));
    module.command(Command::define_type(&module, id));
    module.define();

    let n = &module[id];
    assert_eq!((n.id(), id.to_string()), (id, "0.0".to_string()));
    assert_eq!(n.name(), "N");
    assert_eq!((n.doc(), n.span()), (&doc, Span::new(0, 1)));
    assert_eq!(n.ty(), &unsigned(5, 8));
    let shown = In {
        value: &module,
        names: &module,
    };
    assert_eq!(
        Plain.string_of(&shown),
        "module m@0\n\n(* --- types --- *)\n(** d *)\ntype N@0.0 := u8\n\n(* --- expressions --- *)\n\n(* --- commands --- *)\ndefine N@0.0"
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
    module.define_type(id, unsigned(0, 1));
    module.define_type(id, unsigned(0, 1));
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

#[test]
fn help_its_type_as_written_then_its_doc() {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let n = module.declare_type(node("N".to_string(), 0, 1));
    module.set_doc_of(n, vec!["d".to_string()].into());
    module.define_type(n, unsigned(5, 8));
    let m = module.declare_type(node("M".to_string(), 9, 10));
    module.define_type(m, Type::variable(&crate::AnyScope, node(n, 14, 15)));
    let e = module.declare_type(node("E".to_string(), 16, 17));
    module.define_type(e, Type::error(Span::new(21, 22)));
    module.define();
    let help = |id| {
        Plain.string_of(&TypeHelp {
            def: &module[id],
            names: &module,
        })
    };
    assert_eq!(help(n), "N := u8\n  d");
    assert_eq!(help(m), "M := N");
    assert_eq!(help(e), "E := <error>");
}

#[test]
fn a_fresh_name_shown_and_placed() {
    let mut name = Name::fresh();
    name.set_span(Span::new(2, 3));
    assert_eq!(
        (name.value(), name.source(), name.span()),
        ("_", None, Span::new(2, 3))
    );
}
