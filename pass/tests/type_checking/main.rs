//! `TypeChecking`: the `tir::Module` of a `kir::Module`, its errors read by
//! `Diagnostic`, in an `Env`

mod env;

use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
use diagnostic::{Diagnostic, ResultErrors as _};
use ir::builtin::{Float, Integer, Signed, Unsigned};
use ir::kir;
use ir::kir::{Documented as _, Named as _};
use ir::location::FileKind;
use ir::location::SourceId;
use ir::tir;
use ir::tir::TypeEnv as _;
use ir::tir::Typed as _;
use ir::tir::ty::BuiltinType;
use location::Spanned;
use pass::inference::{self, Infer as _};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, Resolving as _};
use pass::type_checking::{self, Env, TypeChecking as _};

/// the passes up to the type checking, on the inputs of one project; an
/// input with errors is forgotten, as `compile` does
#[derive(Default, Clone)]
struct Session {
    resolver: resolution::Env,
    inference: inference::Env<'static>,
    env: Env<'static>,
    /// inputs typed so far, with errors or not
    inputs: usize,
}

impl Session {
    /// type `src`: the type of each command, or the error codes
    fn run(&mut self, src: &str) -> std::result::Result<Vec<String>, Vec<u8>> {
        let before = self.clone();
        let typed = self.typed(src);
        if typed.is_err() {
            *self = Session {
                inputs: self.inputs,
                ..before
            };
        }
        typed
            .map(|module| {
                let types = module.commands().iter().map(|cmd| match cmd {
                    tir::Command::DefineExpr(id)
                    | tir::Command::Eval(id)
                    | tir::Command::TypeOf(id) => format!("{:?}", module[*id].ty()),
                    tir::Command::DefineType(id) => {
                        format!("{:?}", self.env.ty(*id).expect("kept"))
                    }
                    tir::Command::HelpExpr(_) | tir::Command::HelpType(_) => "help".to_string(),
                });
                types.collect()
            })
            .map_err(|errs| errs.into_iter().map(|err| err.code()).collect())
    }

    fn typed(&mut self, src: &str) -> Result<tir::Module, Vec<Error>> {
        // a module per input, named as in the TUI
        self.inputs += 1;
        let sir = lowered(SourceId::Tui(self.inputs), FileKind::Sandbox, src);
        Ok::<_, Vec<Error>>(sir)
            .then(|sir| Result::from(sir.resolve(&self.resolver)))
            .then(|kir| Result::from(kir.infer(&self.inference).map_errors(Error::from)))
            .inspect(|kir| self.inference.keep(kir))
            .inspect(|kir| self.resolver.keep(kir.clone()))
            .then(|kir| kir.type_check(&self.env))
            .inspect(|tir| self.env.keep(tir))
    }
}

/// the errors of the passes these tests check: the resolution, the inference,
/// the type checking
#[derive(Debug, Clone, Spanned, Diagnostic)]
enum Error {
    Resolution(resolution::Error),
    Inference(inference::Error),
    TypeChecking(type_checking::Error),
}

impl From<resolution::Error> for Error {
    fn from(err: resolution::Error) -> Self {
        Error::Resolution(err)
    }
}

impl From<inference::Error> for Error {
    fn from(err: inference::Error) -> Self {
        Error::Inference(err)
    }
}

impl From<type_checking::Error> for Error {
    fn from(err: type_checking::Error) -> Self {
        Error::TypeChecking(err)
    }
}

/// `src`, a file of `source`, of `kind`, lexed, parsed and lowered
fn lowered(source: SourceId, kind: FileKind, src: &str) -> ir::sir::File {
    Result::from(src.lex(source, kind))
        .ok()
        .and_then(|tokens| Result::from(tokens.parse()).ok())
        .and_then(|pir| Result::from(pir.lower()).ok())
        .unwrap_or_else(|| panic!("lexing or parsing error in {src}"))
}

fn type_source(src: &str) -> std::result::Result<Vec<String>, Vec<u8>> {
    Session::default().run(src)
}

fn builtin(kind: BuiltinType) -> String {
    format!("{:?}", tir::Type::Builtin(kind))
}

#[test]
fn constants_and_variables() {
    assert_eq!(
        type_source("def a := 3\n#eval a\n#eval 'c'\n#eval true"),
        Ok(vec![
            builtin(BuiltinType::Integer(Integer::Signed(Signed::I32))),
            builtin(BuiltinType::Integer(Integer::Signed(Signed::I32))),
            builtin(BuiltinType::Char),
            builtin(BuiltinType::Bool)
        ])
    );
}

#[test]
fn a_use_of_a_type_definition_is_its_type() {
    let char = builtin(BuiltinType::Char);
    assert_eq!(
        type_source("type T := char\ndef c : T := 'x'\n#eval (c : T)"),
        Ok(vec![char.clone(), char.clone(), char])
    );
}

#[test]
fn restriction_unfolds_the_type_and_leaves_the_expression() {
    let mut session = Session::default();
    let module = session
        .typed("type T := char\n#eval ('x' : T)")
        .ok()
        .unwrap();
    let tir::Command::Eval(id) = &module.commands()[1] else {
        panic!("an #eval");
    };
    let expr = module[*id].body();
    assert_eq!(expr.ty(), tir::Type::Builtin(BuiltinType::Char));
    // `e : ty` leaves `e`: the span of `'x'`
    assert_eq!((expr.span().start(), expr.span().end()), (22, 25));
}

#[test]
fn every_type_error() {
    assert_eq!(
        type_source("#eval 3 : char\ndef c : bool := 'x'"),
        Err(vec![2, 2])
    );
}

#[test]
fn a_suffix_forces_the_type_of_a_number() {
    assert_eq!(
        type_source("def a := 300u32\n#eval 42u8\n#eval (7u64 : u64)"),
        Ok(vec![
            unsigned(Unsigned::U32),
            unsigned(Unsigned::U8),
            unsigned(Unsigned::U64),
        ])
    );
    // the number is not the type expected (002)
    assert_eq!(type_source("def b : u16 := 1u8\n#eval 1u8"), Err(vec![2]));
}

#[test]
fn a_number_above_the_largest_type_is_an_error() {
    // 2^128: no type holds it, the inference finds none (INF-002)
    let big = "340282366920938463463374607431768211456";
    assert_eq!(
        type_source(&format!("#eval {big}\ndef a := {big}")),
        Err(vec![2, 2])
    );
    // with a type expected, it does not fit it (INF-002)
    assert_eq!(type_source(&format!("def b : u128 := {big}")), Err(vec![2]));
}

#[test]
fn no_cascade_from_a_broken_definition() {
    // only the original errors: the uses of `a` and `b` fail silently
    assert_eq!(
        type_source("def a : char := 1\n#eval a\ndef b := a\n#check b\n#eval 2 : bool"),
        Err(vec![2, 2])
    );
}

#[test]
fn input_forgotten_after_an_error() {
    let mut session = Session::default();
    assert!(session.run("def a := 1\n#eval 1 : char").is_err());
    // `a` was not kept: the input had an error
    assert_eq!(session.run("#eval a"), Err(vec![2]));
    assert!(session.run("def a := 1").is_ok());
    assert_eq!(
        session.run("#eval a"),
        Ok(vec![builtin(BuiltinType::Integer(Integer::Signed(
            Signed::I32
        )))])
    );
}

#[test]
fn documentation_of_the_definitions() {
    let module = Session::default()
        .typed("(** the answer *) def a := 42\n#help a")
        .ok()
        .unwrap();
    let a = &module.exprs()[0];
    assert_eq!(a.name(), "a");
    assert_eq!(a.doc().lines(), ["the answer".to_string()]);
    let tir::Command::HelpExpr(var) = &module.commands()[1] else {
        panic!("a #help");
    };
    assert_eq!(&module[var.value], a);
}

#[test]
fn definition_as_in_the_kir() {
    let mut session = Session::default();
    let module = session
        .typed("type T := u8\n(** the answer *) def a : T := 42")
        .ok()
        .unwrap();
    let tir::Command::DefineExpr(id) = &module.commands()[1] else {
        panic!("a definition");
    };
    let def = &module[*id];
    assert_eq!(def.name(), "a");
    assert_eq!(def.doc().lines(), ["the answer".to_string()]);
    assert_eq!((def.span().start(), def.span().end()), (35, 36));
    assert_eq!(
        def.ty(),
        tir::Type::Builtin(BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)))
    );
    assert_eq!(def.id().to_string(), "0.0");
    let t = &module.types()[0];
    assert_eq!(
        (t.name(), session.env.ty(t.id())),
        (
            "T",
            Some(&tir::Type::Builtin(BuiltinType::Integer(
                Integer::Unsigned(Unsigned::U8)
            )))
        )
    );
}

#[test]
fn typed_commands_kept_with_errors() {
    let errors = Session::default()
        .typed("#eval 1\n#eval 1 : char\n#check 'c'")
        .err()
        .unwrap_or_default();
    assert_eq!(errors.len(), 1);
    let recovery = errors
        .first()
        .map(|err| Plain::default().message(&err.recovery(), Part::Text));
    assert_eq!(recovery.as_deref(), Some("the command is left out"));
}

/// `src`, a `.scod` file, resolved, inferred and checked: the type of
/// each expression definition, or the error codes
fn forward(src: &str) -> std::result::Result<Vec<tir::Type>, Vec<u8>> {
    let sir = lowered(SourceId::File("m.scod".into()), FileKind::Code, src);
    Ok::<_, Vec<Error>>(sir)
        .then(|sir| Result::from(sir.resolve(&resolution::Env::default())))
        .then(|kir| Result::from((kir.infer(&inference::Env::default())).map_errors(Error::from)))
        .then(|kir| kir.type_check(&Env::default()))
        .map(|tir| tir.exprs().iter().map(|def| def.ty()).collect())
        .map_err(|errs| errs.into_iter().map(|err| err.code()).collect())
}

#[test]
fn a_forward_use_checked() {
    let signed = tir::Type::Builtin(BuiltinType::Integer(Integer::Signed(Signed::I32)));
    assert_eq!(forward("def a := b\ndef b := 1"), Ok(vec![signed, signed]));
    let char_ = tir::Type::Builtin(BuiltinType::Char);
    assert_eq!(
        forward("type A := B\ntype B := char\ndef c : A := 'x'"),
        Ok(vec![char_])
    );
}

#[test]
fn a_cycle_stops_before_the_type_checking() {
    // an error of the resolution: the type checking never sees it
    assert_eq!(forward("def a := b\ndef b := a"), Err(vec![5]));
}

#[test]
fn a_forward_type_kept() {
    let sir = lowered(
        SourceId::File("m.scod".into()),
        FileKind::Code,
        "type A := B\ntype B := char",
    );
    let tir = Ok::<_, Vec<Error>>(sir)
        .then(|sir| Result::from(sir.resolve(&resolution::Env::default())))
        .then(|kir| Result::from((kir.infer(&inference::Env::default())).map_errors(Error::from)))
        .then(|kir| kir.type_check(&Env::default()))
        .ok()
        .unwrap();
    let mut env = Env::default();
    env.keep(&tir);
    let a = tir.types()[0].id();
    assert_eq!(env.ty(a), Some(&tir::Type::Builtin(BuiltinType::Char)));
}

#[test]
fn a_type_kept_as_given() {
    let module = Session::default()
        .typed("type T := u8\ndef a : T := 1\ndef b := 2")
        .ok()
        .unwrap();
    let t = module.types()[0].id();
    let [a, b] = [&module.exprs()[0], &module.exprs()[1]];
    assert!(matches!(a.annotation(), tir::TypeAnnotation::Variable(var) if var.value == t));
    assert!(matches!(b.annotation(), tir::TypeAnnotation::Builtin(_)));
    assert_eq!(
        a.ty(),
        tir::Type::Builtin(BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)))
    );
}

#[test]
fn an_inferred_type_checked() {
    // `a : i32`, inferred, used where a `char` is written
    assert_eq!(type_source("def a := 1\ndef b : char := a"), Err(vec![2]));
}

#[test]
fn the_env_unchanged_by_a_module() {
    let sir = lowered(
        SourceId::Tui(1),
        FileKind::Sandbox,
        "type T := bool\ndef a : T := true",
    );
    let kir = Ok::<_, Vec<Error>>(sir)
        .then(|sir| Result::from(sir.resolve(&resolution::Env::default())))
        .then(|kir| Result::from((kir.infer(&inference::Env::default())).map_errors(Error::from)))
        .ok()
        .unwrap();
    let env = Env::default();
    let module = kir.type_check(&env).ok().unwrap();
    // its definitions declared in a sub env only
    assert_eq!(env.expr(module.exprs()[0].id()), None);
    assert_eq!(env.ty(module.types()[0].id()), None);
}

#[test]
fn the_error_says_both_types() {
    let errors = Session::default()
        .typed("def a : u8 := 3\n#eval a : char")
        .err()
        .unwrap();
    let printer = Plain::default();
    let [err] = &errors[..] else {
        panic!("one error")
    };
    let [title, text, expected, found, help] = [
        (err.title(), Part::Head),
        (err.text(), Part::Text),
        (err.expected(), Part::Text),
        (err.found(), Part::Text),
        (err.help(), Part::Text),
    ]
    .map(|(msg, part)| printer.message(&msg, part));
    assert_eq!(
        (err.code(), title, text, expected, found, help),
        (
            2,
            "Type mismatch.".into(),
            "Found type u8.".into(),
            "char".into(),
            "u8".into(),
            "change this expression so that its type is char, not u8".into()
        )
    );
    // the use of `a`, the thing to change
    assert_eq!((err.span().start(), err.span().end()), (22, 23));
}

#[test]
fn a_check_and_a_help_of_a_type() {
    assert!(type_source("type T := u8\n#check 1\n#help T").is_ok());
}

fn unsigned(ty: Unsigned) -> String {
    builtin(BuiltinType::Integer(Integer::Unsigned(ty)))
}

#[test]
fn a_number_takes_the_type_expected() {
    // the type written on a definition, behind a type definition, `usize`,
    // and `e : ty`
    assert_eq!(
        type_source(
            "def a : u16 := 42\ntype N := u32\ndef n : N := 7\ndef u : usize := 9\n#eval (1 : u64)"
        ),
        Ok(vec![
            unsigned(Unsigned::U16),
            unsigned(Unsigned::U32),
            unsigned(Unsigned::U32),
            unsigned(Unsigned::Usize),
            unsigned(Unsigned::U64),
        ])
    );
}

#[test]
fn a_number_without_a_type_expected_is_an_i32() {
    assert_eq!(
        type_source("def a := 255\ndef b := 256\n#eval 70000"),
        Ok(vec![
            signed(Signed::I32),
            signed(Signed::I32),
            signed(Signed::I32),
        ])
    );
    // above the largest `i32`, it needs a type (INF-002)
    assert_eq!(type_source("#eval 2147483648"), Err(vec![2]));
}

#[test]
fn a_number_out_of_range_is_an_error() {
    // INF-002: the largest value of each type fits, the next one does not
    assert_eq!(
        type_source("def a : u8 := 255"),
        Ok(vec![unsigned(Unsigned::U8)])
    );
    assert_eq!(type_source("def a : u8 := 256"), Err(vec![2]));
    assert_eq!(type_source("#eval (65536 : u16)"), Err(vec![2]));
    assert_eq!(type_source("type N := u8\ndef a : N := 300"), Err(vec![2]));
}

fn signed(ty: Signed) -> String {
    builtin(BuiltinType::Integer(Integer::Signed(ty)))
}

#[test]
fn a_number_takes_a_signed_type_when_written() {
    // written type, and the bounds of `i8`
    assert_eq!(
        type_source("def a : i16 := 300\ndef b : i8 := 127"),
        Ok(vec![signed(Signed::I16), signed(Signed::I8)])
    );
    assert_eq!(type_source("def a : i8 := 128"), Err(vec![2]));
}

#[test]
fn a_number_for_a_type_other_than_an_integer_is_a_mismatch() {
    let errors = Session::default().typed("#eval 3 : char").err().unwrap();
    let [err] = &errors[..] else {
        panic!("one error")
    };
    let printer = Plain::default();
    assert_eq!(
        (err.code(), printer.message(&err.text(), Part::Text)),
        (2, "Found type i32.".into())
    );
}

#[test]
fn a_number_for_another_type_is_a_mismatch() {
    assert_eq!(type_source("def a : bool := 1"), Err(vec![2]));
}

#[test]
fn no_coercion_between_definitions() {
    // `a : u8` is not a `u16`: only a number written takes the type expected
    assert_eq!(type_source("def a := 1\ndef b : u16 := a"), Err(vec![2]));
    assert_eq!(
        type_source("def a : u16 := 1\ndef b : u16 := a"),
        Ok(vec![unsigned(Unsigned::U16), unsigned(Unsigned::U16)])
    );
}

fn float(ty: Float) -> String {
    builtin(BuiltinType::Float(ty))
}

#[test]
fn a_decimal_number_takes_a_floating_point_type() {
    // `f32` by default, the type written, the suffix, behind a type definition
    assert_eq!(
        type_source(
            "type F := f64\ndef a := 1.5\ndef b : f64 := 2.5\ndef c : F := 3.5\n#eval 0.5f32"
        ),
        Ok(vec![
            // the type definition, `a`, `b`, `c`, the `#eval`
            float(Float::F64),
            float(Float::F32),
            float(Float::F64),
            float(Float::F64),
            float(Float::F32),
        ])
    );
}

#[test]
fn an_integer_and_a_decimal_are_of_two_types() {
    // `1.5` for an integer type, `1` for a floating-point one (002)
    assert_eq!(type_source("def a : u8 := 1.5"), Err(vec![2]));
    assert_eq!(type_source("def a : f32 := 1"), Err(vec![2]));
    assert_eq!(type_source("#eval (1 : f64)"), Err(vec![2]));
    // a decimal beyond the largest of its type (INF-003)
    assert_eq!(type_source("def a : f32 := 1.5e39"), Err(vec![3]));
    assert_eq!(type_source("def a : f64 := 1.5e39").map(|v| v.len()), Ok(1));
}

#[test]
#[should_panic(expected = "a number is typed by the inference")]
fn a_number_not_inferred_is_a_bug_of_the_caller() {
    for src in ["def a : u8 := 1", "def a : f32 := 1.5"] {
        let kir = Result::from(
            lowered(SourceId::Tui(1), FileKind::Sandbox, src).resolve(&resolution::Env::default()),
        )
        .ok()
        .unwrap();
        // without the inference
        let _ = kir.type_check(&Env::default());
    }
}

/// a module with `main : ty := value`, built by hand: the parser only gives `u8`
fn main_of(ty: Integer, value: kir::Constant) -> kir::Module {
    use ir::kir::{ExprStore as _, Name};
    let mut module = kir::Module::new(kir::ModuleId(0), SourceId::Tui(0));
    let id = module.declare_expr(Name::fresh());
    module.set_main(id);
    module.command(kir::Command::define_expr(&module, id));
    module.type_expr(
        id,
        kir::Type::builtin(kir::Node {
            value: BuiltinType::Integer(ty),
            span: Default::default(),
        }),
    );
    let body = kir::Expression::constant(kir::Node {
        value,
        span: Default::default(),
    });
    module.define_expr(id, body);
    module.define();
    module
}

#[test]
fn main_is_a_u8() {
    let u8 = Integer::Unsigned(Unsigned::U8);
    // a `u8` body in a `u8` main: kept in the `tir`
    let mut module = main_of(u8, kir::Constant::U8(1));
    let typed = (&module).type_check(&Env::default());
    assert_eq!(typed.expect("no error").main(), module.main());
    // another type: `TYP-002`, with `u8` expected
    module = main_of(Integer::Signed(Signed::I32), kir::Constant::I32(1));
    let errs = (&module).type_check(&Env::default()).unwrap_err();
    assert_eq!(errs.iter().map(|e| e.code()).collect::<Vec<_>>(), [2]);
}
