//! `pir` → `sir`: the artefacts of `pir` dropped, nothing resolved.
//!
//! - one node per construct: keyword variants merged, parentheses dropped
//!   (the span of the expression keeps them), comments and trivia dropped;
//! - the documentation as text: of a definition, the `(** … *)` written just
//!   before its keyword; of the module, the first `(** … *)` of the file
//!   followed by a blank line;
//! - a use is its name and its span (`resolution` resolves it).
//!
//! Structural only: no error.

use crate::{Checked, CheckedResult, Partial};
use ir::location::Spanned;
use ir::token::{Token, Trivia};
use ir::{pir, sir};

// ============================================================================
// Lowerer
// ============================================================================

/// lowers a file; no state between files
#[derive(Debug, Default, Clone, Copy)]
pub struct Lowerer {
    /// print the `sir`; set again by `Stdlib::debug` once the stdlib is loaded
    pub(crate) debug: bool,
}

/// arguments of a `Lowerer`
#[derive(Debug, Default, Clone, Copy)]
pub struct LowererBuilder {
    debug: bool,
}

impl LowererBuilder {
    /// print the `sir`
    pub fn debug(mut self, debug: bool) -> Self {
        self.debug = debug;
        self
    }

    pub fn build(self) -> Lowerer {
        Lowerer { debug: self.debug }
    }
}

impl Lowerer {
    pub fn builder() -> LowererBuilder {
        LowererBuilder::default()
    }

    /// lower every command of `file`
    // both variants hold the whole file: boxing the error saves nothing
    #[allow(clippy::result_large_err)]
    pub fn run(&self, file: &Checked<pir::File>) -> CheckedResult<sir::File> {
        let first = match (file.commands.first(), &file.end) {
            (Some(cmd), _) => leading(&cmd.kind),
            (None, Some(end)) => &end.leading,
            (None, None) => &[][..],
        };
        Partial::ok(sir::File {
            source: file.source.clone(),
            module_doc: module_documentation(first),
            commands: file.commands.iter().map(command).collect(),
        })
        .check_debug(self.debug)
    }
}

/// the trivia before the keyword of a command
fn leading(kind: &pir::CommandKind) -> &[Trivia] {
    match kind {
        pir::CommandKind::ExpressionDefinition { keyword, .. } => &keyword.leading,
        pir::CommandKind::TypeDefinition { keyword, .. } => &keyword.leading,
        pir::CommandKind::Eval { keyword, .. } => &keyword.leading,
        pir::CommandKind::TypeOf { keyword, .. } => &keyword.leading,
        pir::CommandKind::Help { keyword, .. } => &keyword.leading,
    }
}

/// the first documentation comment of the file, if a blank line follows it
fn module_documentation(leading: &[Trivia]) -> Option<sir::Documentation> {
    let first = leading
        .iter()
        .position(|item| matches!(item, Trivia::DocComment(_)))?;
    match (&leading[first], leading.get(first + 1)) {
        (Trivia::DocComment(doc), Some(Trivia::BlankLines)) => Some(doc.0.clone().into()),
        _ => None,
    }
}

/// documentation comment written just before a keyword
fn documentation<T>(keyword: &Token<T>) -> Option<sir::Documentation> {
    match keyword.leading.last() {
        Some(Trivia::DocComment(doc_comment)) => Some(doc_comment.0.clone().into()),
        _ => None,
    }
}

fn command(cmd: &pir::Command) -> sir::Command {
    let kind = match &cmd.kind {
        pir::CommandKind::ExpressionDefinition { keyword, def } => {
            sir::CommandKind::ExpressionDefinition(Box::new(sir::ExpressionDefinition {
                doc: documentation(keyword),
                pattern: pattern(&def.pattern),
                ty: def.typed_by.as_ref().map(|typed_by| ty(&typed_by.ty)),
                body: expression(&def.body),
            }))
        }
        pir::CommandKind::TypeDefinition { keyword, def } => {
            sir::CommandKind::TypeDefinition(sir::TypeDefinition {
                doc: documentation(keyword),
                name: (&def.name).into(),
                ty: ty(&def.ty),
            })
        }
        pir::CommandKind::Eval { expr, .. } => sir::CommandKind::Eval(expression(expr)),
        pir::CommandKind::TypeOf { expr, .. } => sir::CommandKind::TypeOf(expression(expr)),
        pir::CommandKind::Help { var, .. } => sir::CommandKind::Help(var.into()),
    };
    sir::Command {
        kind,
        span: cmd.span(),
    }
}

fn pattern(pattern: &pir::Pattern) -> sir::Pattern {
    match pattern {
        pir::Pattern::Variable(var) => sir::Pattern::Variable(var.into()),
    }
}

fn ty(ty: &pir::Type) -> sir::Type {
    match ty {
        pir::Type::Builtin(b) => sir::Type::Builtin(b.into()),
        pir::Type::Variable(var) => sir::Type::Variable(var.into()),
    }
}

fn constant(constant: &pir::Constant) -> sir::Constant {
    match constant {
        pir::Constant::Builtin(b) => sir::Constant::Bool(sir::Node {
            value: b.value.value(),
            span: b.span(),
        }),
        pir::Constant::Number(n) => sir::Constant::Number(n.into()),
        pir::Constant::Character(c) => sir::Constant::Character(c.into()),
    }
}

fn expression(expr: &pir::Expression) -> sir::Expression {
    let kind = match expr {
        pir::Expression::Variable(var) => sir::ExpressionKind::Variable(var.into()),
        pir::Expression::Constant(c) => sir::ExpressionKind::Constant(constant(c)),
        // the parentheses only widen the span
        pir::Expression::Paren(paren) => expression(&paren.inner).kind,
        pir::Expression::Typed { expr, ty: t, .. } => sir::ExpressionKind::Typed {
            expr: Box::new(expression(expr)),
            ty: ty(t),
        },
    };
    sir::Expression {
        kind,
        span: expr.span(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;
    use ir::location::{SourceId, Span};
    use pp::pretty::{Pretty as _, Theme};
    use sir::ty::BuiltinType;
    use std::ops::Range;

    /// `src` lexed, parsed and lowered
    fn lower(src: &str) -> sir::File {
        let tokens = Lexer::builder()
            .build()
            .run(src)
            .unwrap_or_else(|_| panic!("lexing error in {src}"));
        let pir = Parser::builder()
            .source(SourceId::Repl)
            .build()
            .run(&tokens)
            .unwrap_or_else(|_| panic!("parsing error in {src}"));
        Partial::from(Lowerer::default().run(&pir)).value
    }

    /// `src` lowered, then printed
    fn printed(src: &str) -> String {
        lower(src).make_string(&Theme::default())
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
            ("Eval __Constant_true__.", boolean(true, 5..22)),
            ("Eval __Constant_false__.", boolean(false, 5..23)),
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
                "(** the answer *)\nDef a : __Type_Nat__ := 42.",
                sir::CommandKind::ExpressionDefinition(Box::new(sir::ExpressionDefinition {
                    doc: doc("the answer"),
                    pattern: var_p("a", 22..23),
                    ty: Some(builtin_t(BuiltinType::Nat, 26..38)),
                    body: number(42, 42..44),
                })),
            ),
            (
                "Type T := __Type_Nat__.",
                sir::CommandKind::TypeDefinition(sir::TypeDefinition {
                    doc: None,
                    name: node("T".into(), 5..6),
                    ty: builtin_t(BuiltinType::Nat, 10..22),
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
            ("Ty T := __Type_Nat__.", "Type T := __Type_Nat__."),
        ] {
            assert_eq!(printed(short), printed(long), "{short}");
        }
    }

    #[test]
    fn source_order_kept() {
        // the redefinition and the use before the definition stay as written
        let src = "Eval a.\nDefinition a := 1.\nDefinition a := 2.";
        assert_eq!(printed(src), src);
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
    fn printed_with_its_documentation() {
        let src = "(** m *)\n\n(** d *)\nDefinition a := 1.\nEval a.";
        assert_eq!(printed(src), src);
    }
}
