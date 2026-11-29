use super::{Error, Lowering as _};
use diagnostic::Partial;
use ir::builtin::Integer;
use ir::location::{FileKind, Spanned};
use ir::token::{Token, Trivia};
use ir::{pir, sir};

/// `file` lowered: its documentation and every command, in source order; in
/// a file of code, a command other than a definition is an error (401), left
/// out
pub fn file(file: &pir::File) -> Partial<sir::File, Error> {
    let first = match (file.commands.first(), &file.end) {
        (Some(cmd), _) => leading(cmd),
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
            errors.push(Error::command_outside_a_sandbox(cmd.span()));
            None
        }
    }
}

/// the trivia before the keyword of a command
fn leading(command: &pir::Command) -> &[Trivia] {
    match command {
        pir::Command::ExpressionDefinition { keyword, .. } => keyword.leading(),
        pir::Command::TypeDefinition { keyword, .. } => keyword.leading(),
        pir::Command::Eval { keyword, .. } => keyword.leading(),
        pir::Command::TypeOf { keyword, .. } => keyword.leading(),
        pir::Command::Help { keyword, .. } => keyword.leading(),
    }
}

/// the first documentation comment of the file, if a blank line follows it
fn module_documentation(leading: &[Trivia]) -> Option<sir::Documentation> {
    let first = leading
        .iter()
        .position(|item| matches!(item, Trivia::DocComment(_)))?;
    match (&leading[first], leading.get(first + 1)) {
        (Trivia::DocComment(doc), Some(Trivia::BlankLines)) => Some(doc.lower()),
        _ => None,
    }
}

/// documentation comment written just before a keyword
fn documentation<T>(keyword: &Token<T>) -> Option<sir::Documentation> {
    match keyword.leading().last() {
        Some(Trivia::DocComment(doc_comment)) => Some(doc_comment.lower()),
        _ => None,
    }
}

/// `cmd` lowered: the keyword variant dropped, the documentation of a
/// definition kept
fn command(cmd: &pir::Command) -> sir::Command {
    match cmd {
        pir::Command::ExpressionDefinition { keyword, def } => sir::Command::Definition(
            sir::Definition::Expression(Box::new(sir::ExpressionDefinition {
                doc: documentation(keyword),
                pattern: pattern(&def.pattern),
                ty: def.typed_by.as_ref().map(|typed_by| ty(&typed_by.ty)),
                body: expression(&def.body),
            })),
        ),
        pir::Command::TypeDefinition { keyword, def } => {
            sir::Command::Definition(sir::Definition::Type(Box::new(sir::TypeDefinition {
                doc: documentation(keyword),
                name: (&def.name).into(),
                ty: ty(&def.ty),
            })))
        }
        pir::Command::Eval { expr, .. } => sir::Command::Eval(expression(expr)),
        pir::Command::TypeOf { expr, .. } => sir::Command::TypeOf(expression(expr)),
        pir::Command::Help { var, .. } => sir::Command::Help(var.as_ref().into()),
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
fn constant(constant: &pir::Constant) -> sir::Node<sir::Constant> {
    match constant {
        pir::Constant::Bool(b) => sir::Node {
            value: sir::Constant::Bool(b.value),
            span: b.span,
        },
        pir::Constant::Number(n) => {
            let suffix = n.value.suffix.map(|ty| match ty {
                Integer::Unsigned(ty) => ty,
                Integer::Signed(_) => todo!("sir: the suffix of a signed integer"),
            });
            sir::Node {
                value: sir::Constant::Number(n.value.value.clone(), suffix),
                span: n.span,
            }
        }
        pir::Constant::Character(c) => sir::Node {
            value: sir::Constant::Character(c.value),
            span: c.span,
        },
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
