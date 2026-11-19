//! `pir` → `pir`: the code as the formatter writes it, printed afterwards;
//! used by the formatter only.
//!
//! - the parentheses that change nothing removed: around a whole expression,
//!   or right inside other parentheses; kept around the typed expression of
//!   a typed expression (`(e : A) : B`);
//! - parentheses with a comment before one of them kept: no comment is lost;
//! - a comment trimmed: its non-empty lines, trimmed, one space after `(*`
//!   and before `*)`;
//! - a documentation read as markdown, written back by the printer: one
//!   space after `(**` and before `*)`; a block of startlang in it (no tag,
//!   or `startlang`) formatted, written without its tag, as written if it
//!   has an error;
//! - a number in its base, the prefix and the digits in lowercase, the `_`
//!   written again: by 3 in decimal and octal, by 4 in hexadecimal and binary
//!   (`0XA_b` → `0xab`, `1000000` → `1_000_000`).
//!
//! The layout (lines, indentation) is the printer's.
//!
//! Structural only: no error.

mod formatter;

/// `pir` → `pir`: `pir.format()`
pub trait Formatting {
    /// format every command of the file; structural: no error
    fn format(self) -> Self;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Lexing as _;
    use crate::parsing::Parsing as _;
    use ir::location::{FileKind, SourceId};
    use ir::pir::printer::{Ann, Printer};
    use ir::pir::{self, CommandKind, Expression};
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
        src.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
            .map_errors(crate::Error::from)
            .and_then(|tokens| tokens.parse())
            .into_result()
            .unwrap_or_else(|_| panic!("lexing or parsing error in {src}"))
    }

    /// `src` parsed, formatted, printed
    fn formatted(src: &str) -> String {
        Plain.string_of(&parse(src).format())
    }

    #[test]
    fn useless_parentheses_removed() {
        assert_eq!(formatted("#eval ((a))."), "#eval a.");
        assert_eq!(
            formatted("def b := (true : bool)."),
            "def b := true : bool."
        );
        assert_eq!(formatted("#eval (a) : U."), "#eval a : U.");
    }

    #[test]
    fn parentheses_of_a_typed_expression_typed_kept() {
        assert_eq!(formatted("#check (a : T) : U."), "#check (a : T) : U.");
        assert_eq!(formatted("#eval ((a : T)) : U."), "#eval (a : T) : U.");
    }

    #[test]
    fn parentheses_with_a_comment_kept() {
        assert_eq!(formatted("#eval (* c *) (a)."), "#eval (* c *) (a).");
        let mut file = parse("#eval (a (* c *)).").format();
        let Some(CommandKind::Eval { expr, .. }) = file.commands.pop().map(|c| c.kind) else {
            panic!("not an eval")
        };
        assert!(matches!(*expr, Expression::Paren(_)));
    }

    #[test]
    fn numbers_with_their_base_grouped_again() {
        assert_eq!(formatted("#eval 1000000."), "#eval 1_000_000.");
        assert_eq!(formatted("#eval 1_0."), "#eval 10.");
        assert_eq!(formatted("#eval 0XA_b."), "#eval 0xab.");
        assert_eq!(formatted("#eval 0xFFFFF."), "#eval 0xf_ffff.");
        assert_eq!(formatted("#eval 0B1__0."), "#eval 0b10.");
        assert_eq!(formatted("#eval 0o17777."), "#eval 0o17_777.");
        assert_eq!(formatted("#eval 007."), "#eval 007.");
    }

    #[test]
    fn documentation_written_back_as_markdown() {
        assert_eq!(
            formatted("(**   the  _answer_\n      to __all__ *)\ndef a := 1."),
            "(** the  *answer*\nto **all** *)\ndef a := 1."
        );
        assert_eq!(formatted("(***)\ndef a := 1."), "(***)\ndef a := 1.");
    }

    #[test]
    fn a_block_of_startlang_in_a_documentation_formatted_without_its_tag() {
        assert_eq!(
            formatted("(** e:\n    ```startlang\n    #eval ((a)).\n    ```\n*)\ndef a := 1."),
            "(** e:\n\n```\n#eval a.\n``` *)\ndef a := 1."
        );
        assert_eq!(
            formatted("(** ```\n#eval 1000.\n``` *)\ndef a := 1."),
            "(** ```\n#eval 1_000.\n``` *)\ndef a := 1."
        );
    }

    #[test]
    fn a_block_of_another_language_or_with_an_error_kept() {
        assert_eq!(
            formatted("(** ```sh\n#eval ((a)).\n``` *)\ndef a := 1."),
            "(** ```sh\n#eval ((a)).\n``` *)\ndef a := 1."
        );
        assert_eq!(
            formatted("(** ```\n#eval ((a.\n``` *)\ndef a := 1."),
            "(** ```\n#eval ((a.\n``` *)\ndef a := 1."
        );
    }

    #[test]
    fn comments_trimmed() {
        assert_eq!(
            formatted("(*   a\n      b   *)\ndef a := 1."),
            "(* a\nb *)\ndef a := 1."
        );
    }

    #[test]
    fn a_comment_at_the_end_on_its_own_line() {
        assert_eq!(
            formatted("def a := 1.\n(* end *)\n"),
            "def a := 1.\n(* end *)\n"
        );
        assert_eq!(formatted("(* only *)\n"), "(* only *)\n");
    }

    #[test]
    fn other_commands_unchanged() {
        assert_eq!(formatted("type T := nat."), "type T := nat.");
        assert_eq!(formatted("#help (* c *) a."), "#help (* c *) a.");
    }
}
