use super::error;
use crate::markdown;
use diagnostic::{Error, Partial};
use ir::location::{FileKind, Spanned};
use ir::token::{Token, Trivia};
use ir::{pir, sir};

/// `file` lowered: its documentation and every command, in source order; in
/// a file of code, a command other than a definition is an error (401), left
/// out
pub fn file(file: &pir::File) -> Partial<sir::File> {
    let first = match (file.commands.first(), &file.end) {
        (Some(cmd), _) => leading(&cmd.kind),
        (None, Some(end)) => end.leading(),
        (None, None) => &[][..],
    };
    let mut errors = Vec::new();
    let content = match file.kind {
        FileKind::Code => sir::Content::Code(
            (file.commands.iter())
                .filter_map(|cmd| definition(cmd, &mut errors))
                .collect(),
        ),
        FileKind::Sandbox => sir::Content::Sandbox(file.commands.iter().map(command).collect()),
    };
    Partial::ok(sir::File {
        source: file.source.clone(),
        module_doc: module_documentation(first),
        content,
    })
    .with_errors(errors)
}

/// `cmd` lowered if it is a definition; otherwise its error in `errors`
fn definition(cmd: &pir::Command, errors: &mut Vec<Error>) -> Option<sir::Definition> {
    match command(cmd) {
        sir::Command::Definition(def) => Some(def),
        _ => {
            errors.push(error::command_outside_a_sandbox(cmd.span()));
            None
        }
    }
}

/// the trivia before the keyword of a command
fn leading(kind: &pir::CommandKind) -> &[Trivia] {
    match kind {
        pir::CommandKind::ExpressionDefinition { keyword, .. } => keyword.leading(),
        pir::CommandKind::TypeDefinition { keyword, .. } => keyword.leading(),
        pir::CommandKind::Eval { keyword, .. } => keyword.leading(),
        pir::CommandKind::TypeOf { keyword, .. } => keyword.leading(),
        pir::CommandKind::Help { keyword, .. } => keyword.leading(),
    }
}

/// the first documentation comment of the file, if a blank line follows it
fn module_documentation(leading: &[Trivia]) -> Option<sir::Documentation> {
    let first = leading
        .iter()
        .position(|item| matches!(item, Trivia::DocComment(_)))?;
    match (&leading[first], leading.get(first + 1)) {
        (Trivia::DocComment(doc), Some(Trivia::BlankLines)) => Some(markdown::read(doc)),
        _ => None,
    }
}

/// documentation comment written just before a keyword
fn documentation<T>(keyword: &Token<T>) -> Option<sir::Documentation> {
    match keyword.leading().last() {
        Some(Trivia::DocComment(doc_comment)) => Some(markdown::read(doc_comment)),
        _ => None,
    }
}

/// `cmd` lowered: the keyword variant dropped, the documentation of a
/// definition kept
fn command(cmd: &pir::Command) -> sir::Command {
    match &cmd.kind {
        pir::CommandKind::ExpressionDefinition { keyword, def } => sir::Command::Definition(
            sir::Definition::Expression(Box::new(sir::ExpressionDefinition {
                doc: documentation(keyword),
                pattern: pattern(&def.pattern),
                ty: def.typed_by.as_ref().map(|typed_by| ty(&typed_by.ty)),
                body: expression(&def.body),
            })),
        ),
        pir::CommandKind::TypeDefinition { keyword, def } => {
            sir::Command::Definition(sir::Definition::Type(Box::new(sir::TypeDefinition {
                doc: documentation(keyword),
                name: (&def.name).into(),
                ty: ty(&def.ty),
            })))
        }
        pir::CommandKind::Eval { expr, .. } => sir::Command::Eval(expression(expr)),
        pir::CommandKind::TypeOf { expr, .. } => sir::Command::TypeOf(expression(expr)),
        pir::CommandKind::Help { var, .. } => sir::Command::Help(var.as_ref().into()),
    }
}

/// `pattern` lowered: the name it defines, with its span
fn pattern(pattern: &pir::Pattern) -> sir::Pattern {
    match pattern {
        pir::Pattern::Variable(var) => sir::Pattern::Variable(var.into()),
    }
}

/// `ty` lowered: a built-in type, or a use of a type by its name (not resolved)
fn ty(ty: &pir::Type) -> sir::Type {
    match ty {
        pir::Type::Builtin(b) => sir::Type::Builtin(b.into()),
        pir::Type::Variable(var) => sir::Type::Variable(var.into()),
    }
}

/// `constant` lowered: its value, with its span
fn constant(constant: &pir::Constant) -> sir::Constant {
    match constant {
        pir::Constant::Bool(b) => sir::Constant::Bool(b.into()),
        pir::Constant::Number(n) => sir::Constant::Number(sir::Node {
            value: n.value.value.clone(),
            span: n.span,
        }),
        pir::Constant::Character(c) => sir::Constant::Character(c.into()),
    }
}

/// `expr` lowered: the parentheses dropped, a use of a name not resolved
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
