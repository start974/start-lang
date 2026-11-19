//! `tir`: a typed module, its definitions, its commands

use ir::builtin::BuiltinType;
use ir::kir::{self, ExprStore as _, TypeStore as _};
use ir::location::{SourceId, Span};
use ir::tir::printer::{In, Plain, Printer};
use ir::tir::{
    Command, Constant, Documentation, Documented as _, ExprDef, ExprHelp, Expression, Mismatch,
    Module, ModuleId, Name, NamedStore as _, Node, Type, TypeAnnotation, TypeDef, TypeEnv,
    TypeHelp, TypeId, Typed as _,
};

fn node<T>(value: T) -> Node<T> {
    Node {
        value,
        span: Span::default(),
    }
}

fn source() -> SourceId {
    SourceId::File("m".into())
}

fn three() -> Expression {
    Expression::Constant(Constant::Number(node(3u8.into())))
}

/// the types of `T`, `U`: `nat`
struct Types;

impl TypeEnv for Types {
    fn ty(&self, _: TypeId) -> Option<&Type> {
        Some(BuiltinType::Nat.into())
    }
}

#[test]
fn definitions_by_id_printed_as_given() {
    let doc: Documentation = vec!["d".to_string()].into();
    let mut ids = kir::Module::new(ModuleId(0), source());
    let t = ids.declare_type(node("T".to_string()));
    let u = ids.declare_type(node("U".to_string()));
    let a = ids.declare_expr(node("a".to_string()));
    let b = ids.declare_expr(node("b".to_string()));
    let eval = ids.declare_expr(Name::fresh());
    let mut m = Module::new(ModuleId(0), source()).with_doc(vec!["m".to_string()].into());
    let nat = TypeAnnotation::Builtin(node(BuiltinType::Nat));
    let of_t = TypeAnnotation::Variable(node(t));
    let name = |name: &str| Name::from(node(name.to_string()));
    m.ty(TypeDef::new(t, name("T"), nat).with_doc(doc.clone()));
    // `U := T`, as given
    m.ty(TypeDef::new(u, name("U"), of_t.clone()));
    m.expr(ExprDef::new(a, name("a"), three()).with_doc(doc));
    let def = ExprDef::new(b, name("b"), three());
    m.expr(def.with_ty(of_t, &Types).unwrap());
    m.expr(ExprDef::new(eval, Name::fresh(), three()));
    for cmd in [
        Command::DefineType(t),
        Command::DefineType(u),
        Command::DefineExpr(a),
        Command::DefineExpr(b),
        Command::Eval(eval),
        Command::HelpType(node(t)),
    ] {
        m.command(cmd);
    }
    assert_eq!(
        (m.id(), m.source(), m.name().as_str()),
        (ModuleId(0), &source(), "m")
    );
    assert_eq!(
        (m.exprs().len(), m.types().len(), m.doc().lines().len()),
        (3, 2, 1)
    );
    assert_eq!((m.name_of(eval), m.name_of(t)), ("_", "T"));
    let shown = In {
        value: &m,
        names: &m,
    };
    assert_eq!(
        Plain.to_string(&shown),
        "module m@0\n(** m *)\n\n\
         (* --- types --- *)\n(** d *)\ntype T@0.0 := nat\ntype U@0.1 := T@0.0\n\n\
         (* --- expressions --- *)\n(** d *)\ndef a@0.0 : nat := 3\ndef b@0.1 : T@0.0 := 3\n\
         def _@0.2 : nat := 3\n\n\
         (* --- commands --- *)\ndefine T@0.0\ndefine U@0.1\ndefine a@0.0\ndefine b@0.1\n\
         eval _@0.2\nhelp type T@0.0"
    );
    // the answers of a `Help`: the type of the body, or as given
    let help = |id| ExprHelp {
        def: &m[id],
        names: &m,
    };
    assert_eq!(Plain.to_string(&help(a)), "a : nat\n  d");
    assert_eq!(Plain.to_string(&help(b)), "b : T");
    assert_eq!(m[b].ty(), &Type::Builtin(BuiltinType::Nat));
    let help = |id| TypeHelp {
        def: &m[id],
        names: &m,
    };
    assert_eq!(Plain.to_string(&help(t)), "T := nat\n  d");
    assert_eq!(Plain.to_string(&help(u)), "U := T");
}

#[test]
fn a_body_of_another_type_refused() {
    let mut ids = kir::Module::new(ModuleId(0), source());
    let a = ids.declare_expr(node("a".to_string()));
    let char_ = TypeAnnotation::Builtin(node(BuiltinType::Char));
    let refused =
        ExprDef::new(a, Name::from(node("a".to_string())), three()).with_ty(char_, &Types);
    assert_eq!(
        refused.err(),
        Some(Mismatch {
            expected: Type::Builtin(BuiltinType::Char),
            found: Type::Builtin(BuiltinType::Nat),
            span: Span::default(),
        })
    );
}

#[test]
#[should_panic(expected = "the next id")]
fn a_definition_out_of_order() {
    let mut ids = kir::Module::new(ModuleId(0), source());
    ids.declare_expr(node("a".to_string()));
    let b = ids.declare_expr(node("b".to_string()));
    let name = Name::from(node("b".to_string()));
    let def = ExprDef::new(b, name, three());
    Module::new(ModuleId(0), source()).expr(def);
}

#[test]
#[should_panic(expected = "a definition of the module")]
fn a_command_of_another_module() {
    let mut ids = kir::Module::new(ModuleId(1), source());
    let a = ids.declare_expr(node("a".to_string()));
    Module::new(ModuleId(0), source()).command(Command::Eval(a));
}

#[test]
fn the_name_made_from_the_source() {
    let module = Module::new(ModuleId(0), source());
    assert_eq!((module.source(), module.name().as_str()), (&source(), "m"));
}
