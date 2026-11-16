//! `pir` → `sir`: the artefacts of `pir` dropped, nothing resolved.
//!
//! - one node per construct: keyword variants merged, parentheses dropped
//!   (the span of the expression keeps them), comments and trivia dropped;
//! - the documentation read as markdown (`crate::markdown`): of a definition, the
//!   `(** … *)` written just before its keyword; of the module, the first `(** … *)` of the file
//!   followed by a blank line;
//! - a use is its name and its span (`resolution` resolves it).
//!
//! A file of code holds definitions only: a command there is an error (203),
//! left out.

mod error;
mod lowerer;

use errors::Partial;
use ir::{pir, sir};

/// `pir` → `sir`: `pir.lower()`
pub trait Lowering {
    /// lower every command of the file: the definitions of a file of code,
    /// every command of a sandbox; a command in a file of code left out, with
    /// its error
    fn lower(&self) -> Partial<sir::File>;
}

impl Lowering for pir::File {
    fn lower(&self) -> Partial<sir::File> {
        lowerer::file(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Lexing as _;
    use crate::parsing::Parsing as _;
    use ir::location::{FileKind, SourceId, Span, Spanned as _};
    use ir::sir::printer::{Plain, Printer};
    use sir::ty::BuiltinType;
    use std::ops::Range;

    /// `src`, of `kind`, lexed, parsed and lowered, with every error
    fn lowered(kind: FileKind, src: &str) -> Partial<sir::File> {
        src.lex(SourceId::File("test".into()), kind)
            .and_then(|tokens| tokens.parse())
            .and_then(|pir| pir.lower())
    }

    /// `src`, a sandbox, lexed, parsed and lowered
    fn lower(src: &str) -> sir::File {
        lowered(FileKind::Sandbox, src)
            .into_result()
            .unwrap_or_else(|_| panic!("an error in {src}"))
    }

    /// the commands of a sandbox
    fn commands(file: sir::File) -> Vec<sir::Command> {
        match file.content {
            sir::Content::Sandbox(cmds) => cmds,
            sir::Content::Code(_) => panic!("a sandbox"),
        }
    }

    /// `src` lowered, then printed
    fn printed(src: &str) -> String {
        Plain.to_string(&lower(src))
    }

    /// the last command of `src`
    fn last(src: &str) -> sir::Command {
        commands(lower(src)).pop().expect("a command")
    }

    /// the span `range`
    fn span(range: Range<usize>) -> Span {
        Span::new(range.start, range.end)
    }

    /// `value` at `range`
    fn node<T>(value: T, range: Range<usize>) -> sir::Node<T> {
        sir::Node {
            value,
            span: span(range),
        }
    }

    /// the expression `kind` at `range`
    fn expr(kind: sir::ExpressionKind, range: Range<usize>) -> sir::Expression {
        sir::Expression {
            kind,
            span: span(range),
        }
    }

    /// a use of the type `name` at `range`
    fn var_t(name: &str, range: Range<usize>) -> sir::Type {
        sir::Type::Variable(node(name.into(), range))
    }

    /// the name `name` defined at `range`
    fn var_p(name: &str, range: Range<usize>) -> sir::Pattern {
        sir::Pattern::Variable(node(name.into(), range))
    }

    /// the built-in type `ty` at `range`
    fn builtin_t(ty: BuiltinType, range: Range<usize>) -> sir::Type {
        sir::Type::Builtin(node(ty, range))
    }

    /// a use of the expression `name` at `range`
    fn var_e(name: &str, range: Range<usize>) -> sir::Expression {
        let kind = sir::ExpressionKind::Variable(node(name.into(), range.clone()));
        expr(kind, range)
    }

    /// the constant `c` at `range`, alone in its expression
    fn constant(c: sir::Constant, range: Range<usize>) -> sir::Expression {
        expr(sir::ExpressionKind::Constant(c), range)
    }

    /// the number `value` at `range`
    fn number(value: u8, range: Range<usize>) -> sir::Expression {
        constant(
            sir::Constant::Number(node(value.into(), range.clone())),
            range,
        )
    }

    /// the boolean `value` at `range`
    fn boolean(value: bool, range: Range<usize>) -> sir::Expression {
        constant(sir::Constant::Bool(node(value, range.clone())), range)
    }

    /// the character `value` at `range`
    fn character(value: char, range: Range<usize>) -> sir::Expression {
        constant(sir::Constant::Character(node(value, range.clone())), range)
    }

    fn doc(text: &str) -> Option<sir::Documentation> {
        Some(vec![text.to_string()].into())
    }

    #[test]
    fn a_command_in_a_file_of_code_left_out() {
        let (file, errors) = lowered(FileKind::Code, "def x := 1.\nEval x.\nHelp x.").into_pair();
        let codes: Vec<_> = (&errors)
            .into_iter()
            .map(|err| (err.code(), err.span()))
            .collect();
        // the whole command, keyword and dot
        assert_eq!(codes, [(203, span(12..19)), (203, span(20..27))]);
        let sir::Content::Code(defs) = file.content else {
            panic!("a file of code");
        };
        assert!(matches!(defs[..], [sir::Definition::Expression(_)]));
    }

    #[test]
    fn expressions() {
        let cases = [
            // an unknown name is no error here: nothing is resolved
            ("Eval x.", var_e("x", 5..6)),
            ("Eval 42.", number(42, 5..7)),
            ("Eval true.", boolean(true, 5..9)),
            ("Eval false.", boolean(false, 5..10)),
            ("Eval 'c'.", character('c', 5..8)),
            // the parentheses only widen the span
            (
                "Eval ((x)).",
                sir::Expression {
                    span: span(5..10),
                    ..var_e("x", 7..8)
                },
            ),
            (
                "Eval x : T.",
                expr(
                    sir::ExpressionKind::Typed {
                        expr: Box::new(var_e("x", 5..6)),
                        ty: var_t("T", 9..10),
                    },
                    5..10,
                ),
            ),
            // a typed expression in parentheses: the span of the parentheses
            (
                "Eval (x : T).",
                expr(
                    sir::ExpressionKind::Typed {
                        expr: Box::new(var_e("x", 6..7)),
                        ty: var_t("T", 10..11),
                    },
                    5..12,
                ),
            ),
            ("Eval (* one *) 1 (* still one *).", number(1, 15..16)),
        ];
        for (src, expected) in cases {
            assert_eq!(last(src), sir::Command::Eval(expected), "{src}");
        }
    }

    #[test]
    fn definitions_and_help() {
        let cases = [
            (
                "(** the answer *)\ndef a : nat := 42.",
                sir::Command::Definition(sir::Definition::Expression(Box::new(
                    sir::ExpressionDefinition {
                        doc: doc("the answer"),
                        pattern: var_p("a", 22..23),
                        ty: Some(builtin_t(BuiltinType::Nat, 26..29)),
                        body: number(42, 33..35),
                    },
                ))),
            ),
            (
                "type T := nat.",
                sir::Command::Definition(sir::Definition::Type(sir::TypeDefinition {
                    doc: None,
                    name: node("T".into(), 5..6),
                    ty: builtin_t(BuiltinType::Nat, 10..13),
                })),
            ),
            (
                "(** t *)\ntype T := nat.",
                sir::Command::Definition(sir::Definition::Type(sir::TypeDefinition {
                    doc: doc("t"),
                    name: node("T".into(), 14..15),
                    ty: builtin_t(BuiltinType::Nat, 19..22),
                })),
            ),
            ("Help y.", sir::Command::Help(node("y".into(), 5..6))),
        ];
        for (src, expected) in cases {
            assert_eq!(last(src), expected, "{src}");
        }
    }

    #[test]
    fn keywords_merged() {
        // each variant lowered to the same node, printed with the long keyword
        for (short, long) in [
            ("$ 1.", "Eval 1."),
            ("?: 1.", "TypeOf 1."),
            ("? x.", "Help x."),
        ] {
            assert_eq!(printed(short), printed(long), "{short}");
        }
    }

    #[test]
    fn source_order_kept() {
        // the redefinition and the use before the definition stay as written
        let src = "Eval a.\ndef a := 1.\ndef a := 2.";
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
            ("(** d *)\ndef a := 1.", None, vec![doc("d")]),
            // followed by a blank line: the module
            ("(** m *)\n\ndef a := 1.", doc("m"), vec![None]),
            (
                "(** m *)\n\n(** d *)\ndef a := 1.",
                doc("m"),
                vec![doc("d")],
            ),
            // a comment is not documentation
            ("(* c *)\n\ndef a := 1.", None, vec![None]),
            ("(* c *)\ndef a := 1.", None, vec![None]),
            // a file with only its documentation
            ("(** m *)\n\n", doc("m"), vec![]),
            // after the dot of `a`, on its line: attached to nothing (a
            // warning, beta.6)
            ("def a := 1. (** x *)\ndef b := 2.", None, vec![None, None]),
            // further down and separated from `b`: attached to nothing (a
            // warning, beta.6)
            (
                "def a := 1.\n(** x *)\n\ndef b := 2.",
                None,
                vec![None, None],
            ),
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
        .value;
        // its kind kept
        assert_eq!(parsed.content, sir::Content::Sandbox(Vec::new()));
        assert_eq!(unparsed.content, sir::Content::Code(Vec::new()));
        for file in [parsed, unparsed] {
            assert_eq!(file.module_doc, None);
        }
    }

    #[test]
    fn printed_with_its_documentation() {
        let src = "(** m *)\n\n(** d *)\ndef a := 1.\nEval a.";
        assert_eq!(printed(src), "(** m *)\n\n(** d *)\ndef a := 1\neval a");
    }
}
