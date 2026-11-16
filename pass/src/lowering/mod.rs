//! `pir` → `sir`: the artefacts of `pir` dropped, nothing resolved.
//!
//! - one node per construct: keyword variants merged, parentheses dropped
//!   (the span of the expression keeps them), comments and trivia dropped;
//! - the documentation read as markdown (`crate::markdown`): of a definition, the
//!   `(** … *)` written just before its keyword; of the module, the first `(** … *)` of the file
//!   followed by a blank line;
//! - a use is its name and its span (`resolution` resolves it).
//!
//! Structural only: no error.

mod lowerer;

use ir::{pir, sir};

/// `pir` → `sir`: `pir.lower()`
pub trait Lowering {
    /// lower every command of the file; structural: no error
    fn lower(&self) -> sir::File;
}

impl Lowering for pir::File {
    fn lower(&self) -> sir::File {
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

    /// `src` lexed, parsed and lowered
    fn lower(src: &str) -> sir::File {
        src.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
            .and_then(|tokens| tokens.parse())
            .into_result()
            .map(|pir| pir.lower())
            .unwrap_or_else(|_| panic!("lexing or parsing error in {src}"))
    }

    /// `src` lowered, then printed
    fn printed(src: &str) -> String {
        Plain.to_string(&lower(src))
    }

    /// the last command of `src`
    fn last(src: &str) -> sir::CommandKind {
        lower(src).commands.pop().expect("a command").kind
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
    fn command_span_includes_keyword_and_dot() {
        let file = lower("Def x := 1.\nEval x.");
        assert_eq!(file.commands[0].span(), span(0..11));
        assert_eq!(file.commands[1].span(), span(12..19));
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
            assert_eq!(last(src), sir::CommandKind::Eval(expected), "{src}");
        }
    }

    #[test]
    fn definitions_and_help() {
        let cases = [
            (
                "(** the answer *)\nDef a : nat := 42.",
                sir::CommandKind::ExpressionDefinition(Box::new(sir::ExpressionDefinition {
                    doc: doc("the answer"),
                    pattern: var_p("a", 22..23),
                    ty: Some(builtin_t(BuiltinType::Nat, 26..29)),
                    body: number(42, 33..35),
                })),
            ),
            (
                "Type T := nat.",
                sir::CommandKind::TypeDefinition(sir::TypeDefinition {
                    doc: None,
                    name: node("T".into(), 5..6),
                    ty: builtin_t(BuiltinType::Nat, 10..13),
                }),
            ),
            (
                "(** t *)\nType T := nat.",
                sir::CommandKind::TypeDefinition(sir::TypeDefinition {
                    doc: doc("t"),
                    name: node("T".into(), 14..15),
                    ty: builtin_t(BuiltinType::Nat, 19..22),
                }),
            ),
            ("Help y.", sir::CommandKind::Help(node("y".into(), 5..6))),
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
            ("Def a := 1.", "Definition a := 1."),
            ("Ty T := nat.", "Type T := nat."),
        ] {
            assert_eq!(printed(short), printed(long), "{short}");
        }
    }

    #[test]
    fn source_order_kept() {
        // the redefinition and the use before the definition stay as written
        let src = "Eval a.\nDefinition a := 1.\nDefinition a := 2.";
        assert_eq!(printed(src), "eval a\ndef a := 1\ndef a := 2");
    }

    /// the documentation of the module and of each definition of `src`
    fn docs(src: &str) -> (Option<sir::Documentation>, Vec<Option<sir::Documentation>>) {
        let file = lower(src);
        let defs = file
            .commands
            .iter()
            .filter_map(|cmd| match &cmd.kind {
                sir::CommandKind::ExpressionDefinition(def) => Some(def.doc.clone()),
                _ => None,
            })
            .collect();
        (file.module_doc, defs)
    }

    #[test]
    fn documentation_of_the_module_or_of_the_definition() {
        let cases = [
            // stuck to the definition
            ("(** d *)\nDef a := 1.", None, vec![doc("d")]),
            // followed by a blank line: the module
            ("(** m *)\n\nDef a := 1.", doc("m"), vec![None]),
            (
                "(** m *)\n\n(** d *)\nDef a := 1.",
                doc("m"),
                vec![doc("d")],
            ),
            // a comment is not documentation
            ("(* c *)\n\nDef a := 1.", None, vec![None]),
            ("(* c *)\nDef a := 1.", None, vec![None]),
            // a file with only its documentation
            ("(** m *)\n\n", doc("m"), vec![]),
            // after the dot of `a`, on its line: attached to nothing (a
            // warning, beta.6)
            ("Def a := 1. (** x *)\nDef b := 2.", None, vec![None, None]),
            // further down and separated from `b`: attached to nothing (a
            // warning, beta.6)
            (
                "Def a := 1.\n(** x *)\n\nDef b := 2.",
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
        .lower();
        // its kind kept
        assert_eq!(
            (parsed.kind, unparsed.kind),
            (FileKind::Sandbox, FileKind::Code)
        );
        for file in [parsed, unparsed] {
            assert_eq!(file.module_doc, None);
            assert!(file.commands.is_empty());
        }
    }

    #[test]
    fn printed_with_its_documentation() {
        let src = "(** m *)\n\n(** d *)\nDefinition a := 1.\nEval a.";
        assert_eq!(printed(src), "(** m *)\n\n(** d *)\ndef a := 1\neval a");
    }
}
