use super::markdown;
use ir::location::Spanned;
use ir::token::{Token, Trivia};
use ir::{pir, sir};

/// `file` lowered: its documentation and every command, in source order
pub fn file(file: &pir::File) -> sir::File {
    let first = match (file.commands.first(), &file.end) {
        (Some(cmd), _) => leading(&cmd.kind),
        (None, Some(end)) => &end.leading,
        (None, None) => &[][..],
    };
    sir::File {
        source: file.source.clone(),
        module_doc: module_documentation(first),
        commands: file.commands.iter().map(command).collect(),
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
        (Trivia::DocComment(doc), Some(Trivia::BlankLines)) => {
            Some(markdown::documentation(&doc.0))
        }
        _ => None,
    }
}

/// documentation comment written just before a keyword
fn documentation<T>(keyword: &Token<T>) -> Option<sir::Documentation> {
    match keyword.leading.last() {
        Some(Trivia::DocComment(doc_comment)) => Some(markdown::documentation(&doc_comment.0)),
        _ => None,
    }
}

/// `cmd` lowered: the keyword variant dropped, the documentation of a
/// definition kept, the span of the whole command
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
