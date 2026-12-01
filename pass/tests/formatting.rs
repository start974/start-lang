//! `Formatting`: a `pir::File` as the formatter writes it

use ir::location::{FileKind, SourceId};
use ir::pir::printer::{Ann, Printer};
use ir::pir::{self, Command, Expression};
use pass::formatting::Formatting;
use pass::lexing::Lexing as _;
use pass::parsing::Parsing as _;
use std::fmt;

/// no look, at width 80
struct Plain;

impl Printer<Ann> for Plain {
    fn width(&self) -> usize {
        80
    }

    fn write(&self, _: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }
}

/// `src` parsed
fn parse(src: &str) -> pir::File {
    Result::from(src.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox))
        .ok()
        .and_then(|tokens| Result::from(tokens.parse()).ok())
        .unwrap_or_else(|| panic!("lexing or parsing error in {src}"))
}

/// `src` parsed, formatted, printed
fn formatted(src: &str) -> String {
    Plain.string_of(&parse(src).format())
}

#[test]
fn useless_parentheses_removed() {
    assert_eq!(formatted("#eval ((a))"), "#eval a");
    assert_eq!(formatted("def b := (true : bool)"), "def b := true : bool");
    assert_eq!(formatted("#eval (a) : U"), "#eval a : U");
}

#[test]
fn parentheses_of_a_typed_expression_typed_kept() {
    assert_eq!(formatted("#check (a : T) : U"), "#check (a : T) : U");
    assert_eq!(formatted("#eval ((a : T)) : U"), "#eval (a : T) : U");
}

#[test]
fn parentheses_with_a_comment_kept() {
    assert_eq!(formatted("#eval (* c *) (a)"), "#eval (* c *) (a)");
    let mut file = parse("#eval (a (* c *))").format();
    let Some(Command::Eval { expr, .. }) = file.commands.pop() else {
        panic!("not an eval")
    };
    assert!(matches!(*expr, Expression::Paren(_)));
}

#[test]
fn numbers_with_their_base_grouped_again() {
    assert_eq!(formatted("#eval 1000000"), "#eval 1_000_000");
    assert_eq!(formatted("#eval 1_0"), "#eval 10");
    assert_eq!(formatted("#eval 0XA_b"), "#eval 0xab");
    assert_eq!(formatted("#eval 0xFFFFF"), "#eval 0xf_ffff");
    assert_eq!(formatted("#eval 0B1__0"), "#eval 0b10");
    assert_eq!(formatted("#eval 0o17777"), "#eval 0o17_777");
    assert_eq!(formatted("#eval 007"), "#eval 007");
    // the suffix is not a digit
    assert_eq!(formatted("#eval 1000000u32"), "#eval 1_000_000u32");
    assert_eq!(formatted("#eval 0XFFFFu16"), "#eval 0xffffu16");
}

#[test]
fn documentation_written_back_as_markdown() {
    assert_eq!(
        formatted("(**   the  _answer_\n      to __all__ *)\ndef a := 1"),
        "(** the  *answer*\nto **all** *)\ndef a := 1"
    );
    assert_eq!(formatted("(***)\ndef a := 1"), "(***)\ndef a := 1");
}

#[test]
fn a_block_of_startlang_in_a_documentation_formatted_without_its_tag() {
    assert_eq!(
        formatted("(** e:\n    ```startlang\n    #eval ((a))\n    ```\n*)\ndef a := 1"),
        "(** e:\n\n```\n#eval a\n``` *)\ndef a := 1"
    );
    assert_eq!(
        formatted("(** ```\n#eval 1000\n``` *)\ndef a := 1"),
        "(** ```\n#eval 1_000\n``` *)\ndef a := 1"
    );
}

#[test]
fn a_block_of_another_language_or_with_an_error_kept() {
    assert_eq!(
        formatted("(** ```sh\n#eval ((a))\n``` *)\ndef a := 1"),
        "(** ```sh\n#eval ((a))\n``` *)\ndef a := 1"
    );
    assert_eq!(
        formatted("(** ```\n#eval ((a\n``` *)\ndef a := 1"),
        "(** ```\n#eval ((a\n``` *)\ndef a := 1"
    );
}

#[test]
fn comments_trimmed() {
    assert_eq!(
        formatted("(*   a\n      b   *)\ndef a := 1"),
        "(* a\nb *)\ndef a := 1"
    );
}

#[test]
fn a_comment_at_the_end_on_its_own_line() {
    assert_eq!(
        formatted("def a := 1\n(* end *)\n"),
        "def a := 1\n(* end *)\n"
    );
    assert_eq!(formatted("(* only *)\n"), "(* only *)\n");
}

#[test]
fn other_commands_unchanged() {
    assert_eq!(formatted("type T := u8"), "type T := u8");
    assert_eq!(formatted("#help (* c *) a"), "#help (* c *) a");
}

#[test]
fn a_typed_definition_a_blank_line_and_an_empty_comment() {
    // an empty comment written `(**)`, read again as a comment
    assert_eq!(
        formatted("(**)\n\n(*    *)\ndef a : char := 'c'"),
        "(**)\n\n(**)\ndef a : char := 'c'"
    );
}

#[test]
fn a_double_minus_removed() {
    assert_eq!(formatted("#eval --a"), "#eval a");
    assert_eq!(formatted("#eval -(-a)"), "#eval a");
    assert_eq!(formatted("#eval ---a"), "#eval - a");
    assert_eq!(formatted("#eval -a"), "#eval - a");
    assert_eq!(formatted("#eval - (* c *) -a"), "#eval - (* c *) - a");
}

#[test]
fn a_decimal_is_kept_as_written() {
    for src in ["#eval 1.5", "#eval 1.", "#eval 1_000.25e-3f64"] {
        assert_eq!(formatted(src), src);
    }
}
