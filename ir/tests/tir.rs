//! `tir`: a typed module, its definitions, its commands

use ir::builtin::{Integer, Type as BuiltinType, Unsigned};
use ir::kir::{self, ExprStore as _, TypeStore as _};
use ir::location::{SourceId, Span, Spanned as _, SpannedSet as _};
use ir::printer::DocBuilder as _;
use ir::tir::printer::{PLAIN, Printer};
use ir::tir::{
    Command, Constant, Documentation, Documented as _, ExprDef, Expression, Mismatch, Module,
    ModuleId, Name, NamedStore as _, Node, Type, TypeAnnotation, TypeDef, TypeEnv, TypeId,
    Typed as _,
};
use ir::value::{ExprHelp, TypeHelp};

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
    Expression::Constant(node(Constant::U8(3)))
}

/// the types of `T`, `U`: `u8`
struct Types;

impl TypeEnv for Types {
    fn ty(&self, _: TypeId) -> Option<&Type> {
        Some(&Type::Builtin(BuiltinType::Integer(Integer::Unsigned(
            Unsigned::U8,
        ))))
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
    let unsigned =
        TypeAnnotation::Builtin(node(BuiltinType::Integer(Integer::Unsigned(Unsigned::U8))));
    let of_t = TypeAnnotation::Variable(node(t));
    let name = |name: &str| Name::from(node(name.to_string()));
    m.ty(TypeDef::new(t, name("T"), unsigned).with_doc(doc.clone()));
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
    assert_eq!(
        PLAIN.with_aux(&m).string_of(&m),
        "module m@0\n(** m *)\n\n\
         (* --- types --- *)\n(** d *)\ntype T@0.0 := u8\ntype U@0.1 := T@0.0\n\n\
         (* --- expressions --- *)\n(** d *)\ndef a@0.0 : u8 := 3\ndef b@0.1 : T@0.0 := 3\n\
         def _@0.2 : u8 := 3\n\n\
         (* --- commands --- *)\ndefine T@0.0\ndefine U@0.1\ndefine a@0.0\ndefine b@0.1\n\
         eval _@0.2\nhelp type T@0.0"
    );
    // the answers of a `Help`: the type of the body, or as given
    let help = |id| ExprHelp::from_tir(&m[id], &m);
    assert_eq!(PLAIN.string_of(&help(a)), "a : u8\n  d");
    assert_eq!(PLAIN.string_of(&help(b)), "b : T");
    assert_eq!(
        m[b].ty(),
        Type::Builtin(BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)))
    );
    let help = |id| TypeHelp::from_tir(&m[id], &m);
    assert_eq!(PLAIN.string_of(&help(t)), "T := u8\n  d");
    assert_eq!(PLAIN.string_of(&help(u)), "U := T");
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
            found: Type::Builtin(BuiltinType::Integer(Integer::Unsigned(Unsigned::U8))),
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

#[test]
fn every_expression_and_command_printed() {
    let mut ids = kir::Module::new(ModuleId(0), source());
    let a = ids.declare_expr(node("a".to_string()));
    let b = ids.declare_expr(node("b".to_string()));
    let c = ids.declare_expr(node("c".to_string()));
    let mut m = Module::new(ModuleId(0), source());
    let name = |name: &str| Name::from(node(name.to_string()));
    let char_ = Expression::Constant(node(Constant::Character('x')));
    let mut a_name = name("a");
    a_name.set_span(Span::new(4, 5));
    m.expr(ExprDef::new(a, a_name, char_));
    let use_a = Expression::Variable(
        Node {
            value: a,
            span: Span::new(9, 10),
        },
        Type::Builtin(BuiltinType::Char),
    );
    assert_eq!(
        (use_a.span(), use_a.ty()),
        (Span::new(9, 10), Type::Builtin(BuiltinType::Char))
    );
    m.expr(ExprDef::new(b, name("b"), use_a));
    m.expr(ExprDef::new(
        c,
        name("c"),
        Expression::Constant(node(Constant::Bool(true))),
    ));
    m.command(Command::TypeOf(b));
    m.command(Command::HelpExpr(node(a)));
    let shown = PLAIN.with_aux(&m).string_of(&m);
    assert_eq!(
        shown,
        "module m@0\n\n(* --- types --- *)\n\n(* --- expressions --- *)\n\
         def a@0.0 : char := 'x'\ndef b@0.1 : char := a@0.0\ndef c@0.2 : bool := true\n\n\
         (* --- commands --- *)\ntypeof b@0.1\nhelp expr a@0.0"
    );
    let def = &m[a];
    assert_eq!(
        (def.name_node().value(), def.span()),
        ("a", Span::new(4, 5))
    );
    assert_eq!(
        def.annotation(),
        &TypeAnnotation::Builtin(node(BuiltinType::Char))
    );
}

#[test]
fn a_type_given_at_the_span_of_its_node() {
    let given = TypeAnnotation::from(Node {
        value: Type::Builtin(BuiltinType::Bool),
        span: Span::new(1, 5),
    });
    assert_eq!(given.span(), Span::new(1, 5));
    let types = [
        BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
        BuiltinType::Bool,
        BuiltinType::Char,
    ]
    .map(Type::Builtin);
    let printed: Vec<_> = types.iter().map(|ty| PLAIN.string_of(ty)).collect();
    assert_eq!(printed, ["u8", "bool", "char"]);
    let mut ids = kir::Module::new(ModuleId(0), source());
    let t = ids.declare_type(node("T".to_string()));
    let mut name = Name::from(node("T".to_string()));
    name.set_span(Span::new(5, 6));
    // the span of its name
    assert_eq!(TypeDef::new(t, name, given).span(), Span::new(5, 6));
}

#[test]
fn a_constant_takes_two_pointers() {
    assert!(std::mem::size_of::<Constant>() <= 2 * std::mem::size_of::<usize>());
}

#[test]
fn a_number_in_a_signed_or_unsigned_type() {
    use ir::builtin::{Integer, Signed};
    use num_bigint::BigInt;
    let number = |n: i32, ty: Integer| Constant::number(&BigInt::from(n), ty);
    assert_eq!(number(-128, Signed::I8.into()), Some(Constant::I8(-128)));
    assert_eq!(number(-129, Signed::I8.into()), None);
    assert_eq!(number(255, Unsigned::U8.into()), Some(Constant::U8(255)));
    assert_eq!(number(-1, Unsigned::U8.into()), None);
    assert_eq!(
        Constant::I16(-1).ty(),
        BuiltinType::Integer(Integer::Signed(Signed::I16))
    );
}

#[test]
fn a_floating_point_constant_has_its_type() {
    use ir::builtin::Float;
    assert_eq!(Constant::F32(1.5).ty(), BuiltinType::Float(Float::F32));
    assert_eq!(Constant::F64(1.5).ty(), BuiltinType::Float(Float::F64));
}

#[test]
fn every_integer_type_has_its_constant() {
    use num_bigint::BigInt;
    for ty in Integer::ALL {
        let constant = Constant::number(&BigInt::from(1), ty).expect("1 fits every type");
        assert_eq!(constant.ty(), BuiltinType::Integer(ty));
        // its type is on its node, not written after it
        assert_eq!(PLAIN.string_of(&constant), "1");
    }
}

#[test]
fn a_floating_point_constant_printed_without_its_suffix() {
    use ir::builtin::Float;
    let printed = |constant: Constant| PLAIN.string_of(&constant);
    assert_eq!(printed(Constant::F32(1.5)), "1.5");
    assert_eq!(printed(Constant::F64(1.5)), "1.5");
    assert_eq!(Constant::F64(1.5).ty(), BuiltinType::Float(Float::F64));
}
