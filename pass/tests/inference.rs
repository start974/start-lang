//! `Infer`: the types of a `kir::Module` filled, in an `Env`

use diagnostic::Diagnostic as _;
use ir::kir;
use ir::kir::printer::{In, Plain, Printer};
use ir::location::FileKind;
use ir::location::SourceId;
use pass::inference::{Env, Infer};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, Resolving as _};

/// `src`, a file of `source`, of `kind`, lexed, parsed and lowered
fn lowered(source: SourceId, kind: FileKind, src: &str) -> ir::sir::File {
    Result::from(src.lex(source, kind))
        .ok()
        .and_then(|tokens| Result::from(tokens.parse()).ok())
        .and_then(|pir| Result::from(pir.lower()).ok())
        .unwrap_or_else(|| panic!("lexing or parsing error in {src}"))
}

/// `module` printed
fn show(module: &kir::Module) -> String {
    let shown = In {
        value: module,
        names: module,
    };
    Plain.string_of(&shown)
}

/// `src`, the input `n`, resolved after `scope`, inferred in `env`, then
/// kept in both
fn inferred(scope: &mut resolution::Env, env: &mut Env, n: usize, src: &str) -> kir::Module {
    let module = Result::from(
        Result::from(lowered(SourceId::Tui(n), FileKind::Sandbox, src).resolve(scope))
            .expect("no resolution error")
            .infer(env),
    )
    .expect("no inference error");
    env.keep(&module);
    scope.keep(module.clone());
    module
}

/// `src` alone, inferred and printed
fn infer(src: &str) -> String {
    show(&inferred(
        &mut resolution::Env::default(),
        &mut Env::default(),
        1,
        src,
    ))
}

/// `src`, a `.scod` file, resolved (with its errors), not inferred
fn resolved(src: &str) -> kir::Module {
    let (module, _): (_, Vec<_>) = lowered(SourceId::File("m.scod".into()), FileKind::Code, src)
        .resolve(&resolution::Env::default())
        .into();
    module
}

/// `src`, a `.scod` file, resolved (with its errors) and inferred
fn forward(src: &str) -> kir::Module {
    let (module, _): (_, Vec<_>) = resolved(src).infer(&Env::default()).into();
    module
}

/// `ty`, a type of `module`, printed
fn shown(module: &kir::Module, ty: &kir::Type) -> String {
    let shown = In {
        value: ty,
        names: module,
    };
    Plain.string_of(&shown)
}

/// the types of the expression definitions of `module`, printed
fn types(module: &kir::Module) -> Vec<Option<String>> {
    (module.exprs().iter())
        .map(|def| def.ty().map(|ty| shown(module, ty)))
        .collect()
}

#[test]
fn types_filled_from_the_bodies() {
    assert_eq!(
        infer("type T := char\ndef a := 1\ndef b := a\ndef c := ('x' : T)\ndef d := c"),
        "module input_1@0\n\n(* --- types --- *)\ntype T@0.0 := char\n\n(* --- expressions --- *)\n\
         def a@0.0 : i32 := 1i32\ndef b@0.1 : i32 := a@0.0\n\
         def c@0.2 : T@0.0 := ('x' : T@0.0)\ndef d@0.3 : T@0.0 := c@0.2\n\n(* --- commands --- *)\n\
         define T@0.0\ndefine a@0.0\ndefine b@0.1\ndefine c@0.2\ndefine d@0.3"
    );
}

#[test]
fn the_type_of_a_number_is_its_suffix_or_i32() {
    assert_eq!(
        types(&forward("def a := 1u32\ndef b := 1\ndef c := 300")),
        [Some("u32".into()), Some("i32".into()), Some("i32".into())]
    );
    // a suffix gives a signed type, no number is negative yet
    assert_eq!(
        types(&forward("def a := 5i8\ndef b := 200i16")),
        [Some("i8".into()), Some("i16".into())]
    );
}

#[test]
fn a_number_no_type_holds_has_none() {
    let (module, errors): (_, Vec<_>) = resolved(
        "def a := 340282366920938463463374607431768211456\n\
         def b : u8 := 1",
    )
    .infer(&Env::default())
    .into();
    // INF-002 for `a`, which stays without a type; `b` keeps the one written
    assert_eq!(errors.iter().map(|err| err.code()).collect::<Vec<_>>(), [2]);
    assert_eq!(types(&module), [None, Some("u8".into())]);
}

#[test]
fn a_number_takes_the_type_written() {
    // on a definition, behind a type definition, in `e : ty`, and in a signed type
    let module = forward(
        "type N := u32\ndef a : N := 7\ndef b := (300 : u64)\ndef c : i8 := 127\ndef d : bool := 1",
    );
    assert_eq!(
        show(&module)
            .lines()
            .filter(|line| line.starts_with("def "))
            .collect::<Vec<_>>(),
        [
            "def a@0.0 : N@0.0 := 7u32",
            "def b@0.1 : u64 := (300u64 : u64)",
            "def c@0.2 : i8 := 127i8",
            // not an integer: `i32`, the mismatch is for the checking
            "def d@0.3 : bool := 1i32",
        ]
    );
}

#[test]
fn a_number_out_of_the_type_written_has_none() {
    let (module, errors): (_, Vec<_>) =
        resolved("def a : u8 := 256\ndef b : i8 := 128\ndef c : i8 := 127")
            .infer(&Env::default())
            .into();
    assert_eq!(
        errors.iter().map(|err| err.code()).collect::<Vec<_>>(),
        [2, 2]
    );
    assert_eq!(
        types(&module),
        [Some("u8".into()), Some("i8".into()), Some("i8".into())]
    );
}

#[test]
fn a_written_type_kept() {
    assert_eq!(
        infer("type T := bool\ndef a : T := true\ndef b := a"),
        "module input_1@0\n\n(* --- types --- *)\ntype T@0.0 := bool\n\n(* --- expressions --- *)\n\
         def a@0.0 : T@0.0 := true\ndef b@0.1 : T@0.0 := a@0.0\n\n(* --- commands --- *)\n\
         define T@0.0\ndefine a@0.0\ndefine b@0.1"
    );
}

#[test]
fn the_type_of_a_previous_module() {
    let (mut scope, mut env) = (resolution::Env::default(), Env::default());
    let previous = inferred(
        &mut scope,
        &mut env,
        1,
        "type T := bool\ndef a := (true : T)",
    );
    let module = inferred(&mut scope, &mut env, 2, "def b := a");
    // the type of `a`, as written there
    assert!(module.exprs()[0].ty().is_some());
    assert_eq!(module.exprs()[0].ty(), previous.exprs()[0].ty());
}

#[test]
fn a_use_of_a_previous_module_printed_with_its_id() {
    let (mut scope, mut env) = (resolution::Env::default(), Env::default());
    inferred(&mut scope, &mut env, 1, "type T := bool\ndef a : T := true");
    let module = inferred(&mut scope, &mut env, 2, "def b := a");
    // the names of the previous module taken from the env
    let shown = Plain.string_of(&In {
        value: &module,
        names: &scope,
    });
    assert!(shown.contains("def b@1.0 : T@0.0 := a@0.0"), "{shown}");
}

#[test]
fn the_numbers_of_a_body_are_typed() {
    // a body without a written type has its number typed by the smallest type, a
    // written type is the one its number takes
    let module = forward("def a := 1\ndef b : u16 := 2\ndef c := 3u32\ndef d := a");
    assert_eq!(
        show(&module)
            .lines()
            .filter(|line| line.starts_with("def "))
            .collect::<Vec<_>>(),
        [
            "def a@0.0 : i32 := 1i32",
            "def b@0.1 : u16 := 2u16",
            "def c@0.2 : u32 := 3u32",
            "def d@0.3 : i32 := a@0.0",
        ]
    );
}

#[test]
fn a_module_leaves_its_env_unchanged() {
    let env = Env::default();
    let module = resolved("def a := true\ndef b := a").infer(&env).get();
    assert_eq!(types(&module), [Some("bool".into()), Some("bool".into())]);
    // its definitions declared in a sub env only
    assert!(
        module
            .exprs()
            .iter()
            .all(|def| env.expr(def.id()).is_none())
    );
}

#[test]
fn a_sub_env_sees_its_parent() {
    let module = resolved("def a : bool := true\ndef b : char := 'x'");
    let [a, b] = module.exprs() else {
        panic!("two definitions")
    };
    let (bool_, char_) = (a.ty().expect("written"), b.ty().expect("written"));
    let mut env = Env::default();
    env.declare(a.id(), bool_.clone());
    let mut sub = env.sub();
    sub.declare(b.id(), char_.clone());
    // the parent seen, a declaration of the sub env shadows it
    assert_eq!(sub.expr(a.id()), Some(bool_));
    sub.declare(a.id(), char_.clone());
    assert_eq!(sub.expr(a.id()), Some(char_));
    // the parent unchanged
    assert_eq!(env.expr(a.id()), Some(bool_));
    assert_eq!(env.expr(b.id()), None);
}

#[test]
fn a_forward_use_inferred_first() {
    assert_eq!(
        show(&forward("def a := b\ndef b := 1")),
        "module m@0\n\n(* --- types --- *)\n\n(* --- expressions --- *)\ndef b@0.0 : i32 := 1i32\ndef a@0.1 : i32 := b@0.0\n\n(* --- commands --- *)\ndefine a@0.1\ndefine b@0.0"
    );
}

#[test]
fn a_type_left_empty() {
    // a body in error
    assert_eq!(
        types(&forward("def a := x\ndef b := 1")),
        [None, Some("i32".into())]
    );
    // a cycle
    assert_eq!(types(&forward("def a := b\ndef b := a")), [None, None]);
}

#[test]
fn a_decimal_takes_the_type_written_or_f32() {
    // `f32` with none, the type written, behind a type definition, in `e : ty`
    let module = forward(
        "type F := f32\ndef a := 1.5\ndef b : f32 := 1.5\ndef c : F := 2.5\ndef d := (0.5 : f32)\ndef e := 1.5f32",
    );
    assert_eq!(
        show(&module)
            .lines()
            .filter(|line| line.starts_with("def "))
            .collect::<Vec<_>>(),
        [
            "def a@0.0 : f32 := 1.5f32",
            "def b@0.1 : f32 := 1.5f32",
            "def c@0.2 : F@0.0 := 2.5f32",
            "def d@0.3 : f32 := (0.5f32 : f32)",
            "def e@0.4 : f32 := 1.5f32",
        ]
    );
}

#[test]
fn a_decimal_and_an_integer_are_not_of_each_other_s_type() {
    // typed forward, the mismatch is for the checking
    let module = forward("def a : u8 := 1.5\ndef b : f32 := 1");
    assert_eq!(
        show(&module)
            .lines()
            .filter(|line| line.starts_with("def "))
            .collect::<Vec<_>>(),
        ["def a@0.0 : u8 := 1.5f32", "def b@0.1 : f32 := 1i32"]
    );
}

#[test]
fn a_decimal_infinite_in_its_type_has_none() {
    let (module, errors): (_, Vec<_>) = resolved(
        "def a : f32 := 1.5e39\ndef b := 1.5e400\ndef c : f64 := 1.5e39\ndef d : f32 := 1.5e38",
    )
    .infer(&Env::default())
    .into();
    // INF-003 for `a` and `b` (in `f32`, by default)
    assert_eq!(
        errors.iter().map(|err| err.code()).collect::<Vec<_>>(),
        [3, 3]
    );
    assert_eq!(
        types(&module),
        [
            Some("f32".into()),
            None,
            Some("f64".into()),
            Some("f32".into())
        ]
    );
}

#[test]
fn an_integer_above_i32_needs_a_type() {
    let (module, errors): (_, Vec<_>) =
        resolved("def a := 2147483647\ndef b := 2147483648\ndef c : u64 := 2147483648")
            .infer(&Env::default())
            .into();
    // INF-002 for `b` only: `i32` is the type of a number without one
    assert_eq!(errors.iter().map(|err| err.code()).collect::<Vec<_>>(), [2]);
    assert_eq!(
        types(&module),
        [Some("i32".into()), None, Some("u64".into())]
    );
}
