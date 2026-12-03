//! `Lowering`: the `sir::File` of a `pir::File`, its errors read by
//! `Diagnostic`

use diagnostic::Diagnostic as _;
use diagnostic::Partial;
use diagnostic::printer::{ErrorPrinter as _, Part};
use ir::builtin::{Integer, Unsigned};
use ir::location::{FileKind, SourceId, Span, Spanned as _};
use ir::sir::printer::{PLAIN, Printer};
use ir::token::DocComment;
use ir::{pir, sir};
use num_bigint::BigUint;
use pass::lexing::Lexing as _;
use pass::lowering::{Error, Lowering as _};
use pass::parsing::Parsing as _;
use sir::ty::BuiltinType;
use std::ops::Range;

/// `src`, of `kind`, lexed, parsed and lowered, with every error
fn lowered(kind: FileKind, src: &str) -> Partial<sir::File, Error> {
    Result::from(src.lex(SourceId::File("test".into()), kind))
        .ok()
        .and_then(|tokens| Result::from(tokens.parse()).ok())
        .unwrap_or_else(|| panic!("lexing or parsing error in {src}"))
        .lower()
}

/// `src`, a sandbox, lexed, parsed and lowered
fn lower(src: &str) -> sir::File {
    Result::from(lowered(FileKind::Sandbox, src)).unwrap_or_else(|_| panic!("an error in {src}"))
}

/// the commands of a sandbox
fn commands(file: sir::File) -> Vec<sir::Command> {
    match file.content {
        sir::Content::Sandbox(sandbox) => sandbox.commands,
        sir::Content::Code(_) => panic!("a sandbox"),
    }
}

/// `src` lowered, then printed
fn printed(src: &str) -> String {
    PLAIN.string_of(&lower(src))
}

/// the last command of `src`
fn last(src: &str) -> sir::Command {
    commands(lower(src)).pop().expect("a command")
}

/// the span `range`
fn span(range: Range<u32>) -> Span {
    Span::new(range.start, range.end)
}

/// `value` at `range`
fn node<T>(value: T, range: Range<u32>) -> sir::Node<T> {
    sir::Node {
        value,
        span: span(range),
    }
}

/// a use of the type `name` at `range`
fn var_t(name: &str, range: Range<u32>) -> sir::Type {
    sir::Type::Variable(node(name.into(), range))
}

/// the name `name` defined at `range`
fn var_p(name: &str, range: Range<u32>) -> sir::Pattern {
    sir::Pattern::Variable(node(name.into(), range))
}

/// the built-in type `ty` at `range`
fn builtin_t(ty: BuiltinType, range: Range<u32>) -> sir::Type {
    sir::Type::Builtin(node(ty, range))
}

/// a use of the expression `name` at `range`
fn var_e(name: &str, range: Range<u32>) -> sir::Expression {
    sir::Expression::Variable(node(name.into(), range))
}

/// the constant `c` at `range`, alone in its expression
fn constant(c: sir::Constant, range: Range<u32>) -> sir::Expression {
    sir::Expression::Constant(node(c, range))
}

/// the number `value` at `range`
fn number(value: u8, range: Range<u32>) -> sir::Expression {
    constant(BigUint::from(value).into(), range)
}

/// the boolean `value` at `range`
fn boolean(value: bool, range: Range<u32>) -> sir::Expression {
    constant(sir::Constant::Bool(value), range)
}

/// the character `value` at `range`
fn character(value: char, range: Range<u32>) -> sir::Expression {
    constant(sir::Constant::Character(value), range)
}

fn doc(text: &str) -> Option<sir::Documentation> {
    Some(vec![text.to_string()].into())
}

#[test]
fn a_command_in_a_file_of_code_left_out() {
    let (file, errors): (_, Vec<_>) =
        lowered(FileKind::Code, "def x := 1\n#eval x\n#help x").into();
    let codes: Vec<_> = errors.iter().map(|err| (err.code(), err.span())).collect();
    // the whole command, keyword and dot
    assert_eq!(codes, [(2, span(11..18)), (2, span(19..26))]);
    let sir::Content::Code(code) = file.content else {
        panic!("a file of code");
    };
    assert!(matches!(
        code.definitions[..],
        [sir::Definition::Expression(_)]
    ));
}

#[test]
fn main_in_a_file_of_code_defines_main() {
    let file = Result::from(lowered(FileKind::Code, "(** m *)\nmain : u8 := 0"))
        .unwrap_or_else(|_| panic!("an error"));
    let sir::Content::Code(code) = file.content else {
        panic!("a file of code");
    };
    let expected = sir::definition::Main {
        doc: doc("m"),
        span: span(9..13),
        ty: builtin_t(
            BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
            16..18,
        ),
        body: number(0, 22..23),
    };
    assert_eq!(code.main, Some(expected));
    assert!(code.definitions.is_empty());
}

#[test]
fn main_in_a_sandbox_left_out() {
    let (file, errors): (_, Vec<_>) =
        lowered(FileKind::Sandbox, "def a := 1\nmain : u8 := 0").into();
    let codes: Vec<_> = errors.iter().map(|err| (err.code(), err.span())).collect();
    assert_eq!(codes, [(3, span(11..25))]);
    assert_eq!(commands(file).len(), 1);
}

#[test]
fn the_error_of_a_main_in_a_sandbox() {
    let errors = Vec::from(lowered(FileKind::Sandbox, "main : u8 := 0"));
    let printer = diagnostic::printer::Plain::default();
    let [title, text, recovery, help] = [
        (errors[0].title(), Part::Head),
        (errors[0].text(), Part::Text),
        (errors[0].recovery(), Part::Text),
        (errors[0].help(), Part::Text),
    ]
    .map(|(msg, part)| printer.message(&msg, part));
    assert_eq!(title, "Main in a sandbox.");
    assert_eq!(
        text,
        "A sandbox (`.snbx`) is not a program: it has no `main`."
    );
    assert_eq!(recovery, "the `main` is left out");
    assert_eq!(help, "write `main` in a `.scod`, or remove it");
}

#[test]
fn the_error_of_a_command_in_a_file_of_code() {
    let errors = Vec::from(lowered(FileKind::Code, "#eval 1"));
    let printer = diagnostic::printer::Plain::default();
    let [title, text, recovery, help] = [
        (errors[0].title(), Part::Head),
        (errors[0].text(), Part::Text),
        (errors[0].recovery(), Part::Text),
        (errors[0].help(), Part::Text),
    ]
    .map(|(msg, part)| printer.message(&msg, part));
    assert_eq!(title, "Command outside a sandbox.");
    assert_eq!(text, "A file of code (`.scod`) has no command.");
    assert_eq!(recovery, "the command is left out");
    assert_eq!(
        help,
        "write the commands (`#eval`, `#check`, `#help`) in a `.snbx`, or in the TUI"
    );
}

#[test]
fn expressions() {
    let cases = [
        // an unknown name is no error here: nothing is resolved
        ("#eval x", var_e("x", 6..7)),
        ("#eval 42", number(42, 6..8)),
        // a suffix is kept on the number
        (
            "#eval 42u8",
            constant(
                sir::Constant::Number(sir::Number {
                    value: 42u8.into(),
                    suffix: Some(Unsigned::U8.into()),
                }),
                6..10,
            ),
        ),
        ("#eval true", boolean(true, 6..10)),
        ("#eval false", boolean(false, 6..11)),
        ("#eval 'c'", character('c', 6..9)),
        // the parentheses are dropped, with their span
        ("#eval ((x))", var_e("x", 8..9)),
        (
            "#eval x : T",
            sir::Expression::Typed {
                expr: Box::new(var_e("x", 6..7)),
                ty: var_t("T", 10..11),
            },
        ),
        (
            "#eval (x : T)",
            sir::Expression::Typed {
                expr: Box::new(var_e("x", 7..8)),
                ty: var_t("T", 11..12),
            },
        ),
        ("#eval (* one *) 1 (* still one *)", number(1, 16..17)),
    ];
    for (src, expected) in cases {
        assert_eq!(last(src), sir::Command::Eval(expected), "{src}");
    }
}

#[test]
fn definitions_and_help() {
    let cases = [
        (
            "(** the answer *)\ndef a : u16 := 42",
            sir::Command::Definition(sir::Definition::Expression(Box::new(
                sir::definition::Expression {
                    doc: doc("the answer"),
                    pattern: var_p("a", 22..23),
                    ty: Some(builtin_t(
                        BuiltinType::Integer(Integer::Unsigned(Unsigned::U16)),
                        26..29,
                    )),
                    body: number(42, 33..35),
                },
            ))),
        ),
        (
            "type T := u16",
            sir::Command::Definition(sir::Definition::Type(Box::new(sir::definition::Type {
                doc: None,
                name: node("T".into(), 5..6),
                ty: builtin_t(
                    BuiltinType::Integer(Integer::Unsigned(Unsigned::U16)),
                    10..13,
                ),
            }))),
        ),
        (
            "(** t *)\ntype T := u16",
            sir::Command::Definition(sir::Definition::Type(Box::new(sir::definition::Type {
                doc: doc("t"),
                name: node("T".into(), 14..15),
                ty: builtin_t(
                    BuiltinType::Integer(Integer::Unsigned(Unsigned::U16)),
                    19..22,
                ),
            }))),
        ),
        ("#help y", sir::Command::Help(node("y".into(), 6..7))),
    ];
    for (src, expected) in cases {
        assert_eq!(last(src), expected, "{src}");
    }
}

#[test]
fn source_order_kept() {
    // the redefinition and the use before the definition stay as written
    let src = "#eval a\ndef a := 1\ndef a := 2";
    assert_eq!(printed(src), "eval a\ndef a := 1\ndef a := 2");
}

/// the documentation of the module and of each definition of `src`
fn docs(src: &str) -> (Option<sir::Documentation>, Vec<Option<sir::Documentation>>) {
    let file = lower(src);
    let module_doc = file.module_doc.clone();
    let defs = commands(file)
        .into_iter()
        .filter_map(|cmd| match cmd {
            sir::Command::Definition(sir::Definition::Expression(def)) => Some(def.doc),
            _ => None,
        })
        .collect();
    (module_doc, defs)
}

#[test]
fn documentation_of_the_module_or_of_the_definition() {
    let cases = [
        // stuck to the definition
        ("(** d *)\ndef a := 1", None, vec![doc("d")]),
        // followed by a blank line: the module
        ("(** m *)\n\ndef a := 1", doc("m"), vec![None]),
        ("(** m *)\n\n(** d *)\ndef a := 1", doc("m"), vec![doc("d")]),
        // a comment is not documentation
        ("(* c *)\n\ndef a := 1", None, vec![None]),
        ("(* c *)\ndef a := 1", None, vec![None]),
        // before a command too
        ("(** m *)\n\n#check a", doc("m"), vec![]),
        // a file with only its documentation
        ("(** m *)\n\n", doc("m"), vec![]),
        // after `a` on its line: before `b`, documents `b`
        (
            "def a := 1 (** x *)\ndef b := 2",
            None,
            vec![None, doc("x")],
        ),
        // further down and separated from `b`: attached to nothing (a
        // warning, beta.6)
        ("def a := 1\n(** x *)\n\ndef b := 2", None, vec![None, None]),
    ];
    for (src, module, defs) in cases {
        assert_eq!(docs(src), (module, defs), "{src}");
    }
}

#[test]
fn empty_file() {
    // parsed up to its end, or not (no `end`)
    let parsed = lower("");
    let unparsed = pir::File {
        source: SourceId::File("test.scod".into()),
        kind: FileKind::Code,
        commands: Vec::new(),
        end: None,
    }
    .lower()
    .get();
    // its kind kept
    assert_eq!(
        parsed.content,
        sir::Content::Sandbox(sir::Sandbox::default())
    );
    assert_eq!(unparsed.content, sir::Content::Code(sir::Code::default()));
    for file in [parsed, unparsed] {
        assert_eq!(file.module_doc, None);
    }
}

#[test]
fn printed_with_its_documentation() {
    let src = "(** m *)\n\n(** d *)\ndef a := 1\n#eval a";
    assert_eq!(printed(src), "(** m *)\n\n(** d *)\ndef a := 1\neval a");
}

#[test]
fn a_documentation_read_as_markdown_or_kept() {
    let read = DocComment::Raw(" *a*".into()).lower().get();
    assert_eq!(
        read.blocks(),
        [sir::Block::Paragraph(vec![sir::Inline::Emphasis(vec![
            sir::Inline::Text("a".into())
        ])])]
    );
    let kept = DocComment::Markdown(read.clone()).lower().get();
    assert_eq!(kept, read);
}

#[test]
fn a_decimal_keeps_its_exact_value_and_suffix() {
    assert_eq!(printed("#eval 1.5"), "eval 1.5");
    assert_eq!(printed("#eval 1_000.25e-3"), "eval 1.00025");
    assert_eq!(printed("#eval 1.5f32"), "eval 1.5f32");
    // a point is shown even when the value is whole
    assert_eq!(printed("#eval 1."), "eval 1.0");
    assert_eq!(printed("#eval 1.e3f64"), "eval 1000.0f64");
    let sir::Command::Eval(sir::Expression::Constant(c)) = last("#eval 1.5f64") else {
        panic!("not a constant")
    };
    assert_eq!(
        c.value,
        sir::Constant::Decimal(sir::Decimal {
            value: "1.5".parse().unwrap(),
            suffix: Some(ir::builtin::Float::F64)
        })
    );
}

#[test]
fn a_number_is_checked_against_its_suffix() {
    let codes = |src: &str| {
        let errors: Vec<_> = lowered(FileKind::Sandbox, src).into();
        errors.iter().map(|err| err.code()).collect::<Vec<_>>()
    };
    // the largest of the type fits
    for src in ["#eval 255u8", "#eval 127i8", "#eval 0x7FFF_FFFFi32"] {
        assert_eq!(codes(src), [], "{src}");
    }
    // above the largest
    for src in ["#eval 256u8", "#eval 128i8"] {
        assert_eq!(codes(src), [4], "{src}");
    }
}

#[test]
fn a_decimal_is_checked_against_its_suffix() {
    let codes = |src: &str| {
        let errors: Vec<_> = lowered(FileKind::Sandbox, src).into();
        errors.iter().map(|err| err.code()).collect::<Vec<_>>()
    };
    for src in ["#eval 1.5e38f32", "#eval 1.5e39f64", "#eval 1.5e400"] {
        assert_eq!(codes(src), [], "{src}");
    }
    for src in ["#eval 1.5e39f32", "#eval 1.5e400f64"] {
        assert_eq!(codes(src), [5], "{src}");
    }
}

#[test]
fn a_number_out_of_its_suffix_is_kept() {
    assert_eq!(printed_with_errors("#eval 256u8"), "eval 256u8");
    assert_eq!(printed_with_errors("#eval 200i8"), "eval 200i8");
}

/// `src` lowered with its errors, then printed
fn printed_with_errors(src: &str) -> String {
    let (file, _): (_, Vec<_>) = lowered(FileKind::Sandbox, src).into();
    PLAIN.string_of(&file)
}

#[test]
fn a_second_main_left_out() {
    let (file, errors): (_, Vec<_>) =
        lowered(FileKind::Code, "main : u8 := 1\ndef a := 2\nmain : u8 := 3").into();
    let codes: Vec<_> = errors.iter().map(|err| (err.code(), err.span())).collect();
    assert_eq!(codes, [(6, span(26..40))]);
    let sir::Content::Code(code) = file.content else {
        panic!("a file of code");
    };
    // the first one is kept, the definitions too
    assert_eq!(code.main.map(|main| main.body), Some(number(1, 13..14)));
    assert_eq!(code.definitions.len(), 1);
}

#[test]
fn the_error_of_a_second_main() {
    let errors = Vec::from(lowered(FileKind::Code, "main : u8 := 1\nmain : u8 := 2"));
    let printer = diagnostic::printer::Plain::default();
    let [title, text, recovery, help] = [
        (errors[0].title(), Part::Head),
        (errors[0].text(), Part::Text),
        (errors[0].recovery(), Part::Text),
        (errors[0].help(), Part::Text),
    ]
    .map(|(msg, part)| printer.message(&msg, part));
    assert_eq!(title, "Main twice.");
    assert_eq!(
        text,
        "A file of code has one `main`: this one comes after the first."
    );
    assert_eq!(recovery, "the second `main` is left out");
    assert_eq!(help, "remove one of the two `main`");
}
