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
//!   space after `(**` and before `*)`;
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
            .and_then(|tokens| tokens.parse())
            .into_result()
            .unwrap_or_else(|_| panic!("lexing or parsing error in {src}"))
    }

    /// `src` parsed, formatted, printed
    fn formatted(src: &str) -> String {
        Plain.to_string(&parse(src).format())
    }

    #[test]
    fn useless_parentheses_removed() {
        assert_eq!(formatted("Eval ((a))."), "Eval a.");
        assert_eq!(
            formatted("Def b := (true : bool)."),
            "Def b := true : bool."
        );
        assert_eq!(formatted("Eval (a) : U."), "Eval a : U.");
    }

    #[test]
    fn parentheses_of_a_typed_expression_typed_kept() {
        assert_eq!(formatted("TypeOf (a : T) : U."), "TypeOf (a : T) : U.");
        assert_eq!(formatted("Eval ((a : T)) : U."), "Eval (a : T) : U.");
    }

    #[test]
    fn parentheses_with_a_comment_kept() {
        assert_eq!(formatted("Eval (* c *) (a)."), "Eval (* c *) (a).");
        let mut file = parse("Eval (a (* c *)).").format();
        let Some(CommandKind::Eval { expr, .. }) = file.commands.pop().map(|c| c.kind) else {
            panic!("not an eval")
        };
        assert!(matches!(expr, Expression::Paren(_)));
    }

    #[test]
    fn numbers_with_their_base_grouped_again() {
        assert_eq!(formatted("Eval 1000000."), "Eval 1_000_000.");
        assert_eq!(formatted("Eval 1_0."), "Eval 10.");
        assert_eq!(formatted("Eval 0XA_b."), "Eval 0xab.");
        assert_eq!(formatted("Eval 0xFFFFF."), "Eval 0xf_ffff.");
        assert_eq!(formatted("Eval 0B1__0."), "Eval 0b10.");
        assert_eq!(formatted("Eval 0o17777."), "Eval 0o17_777.");
        assert_eq!(formatted("Eval 007."), "Eval 007.");
    }

    #[test]
    fn documentation_written_back_as_markdown() {
        assert_eq!(
            formatted("(**   the  _answer_\n      to __all__ *)\nDef a := 1."),
            "(** the  *answer*\nto **all** *)\nDef a := 1."
        );
        assert_eq!(formatted("(***)\nDef a := 1."), "(***)\nDef a := 1.");
    }

    #[test]
    fn comments_trimmed() {
        assert_eq!(
            formatted("(*   a\n      b   *)\nDef a := 1."),
            "(* a\nb *)\nDef a := 1."
        );
    }

    #[test]
    fn other_commands_unchanged() {
        assert_eq!(formatted("Type T := nat."), "Type T := nat.");
        assert_eq!(formatted("Help (* c *) a."), "Help (* c *) a.");
    }
}
