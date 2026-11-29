use super::error::{CommandOutsideASandbox, WorkInProgress};
use super::{Error, Lowering as _};
use diagnostic::Partial;
use ir::location::{FileKind, Span, Spanned};
use ir::sir::Node;
use ir::token::{Token, Trivia};
use ir::{pir, sir};

/// `file` lowered: its documentation and every command, in source order; in
/// a file of code, a command other than a definition is an error (002), left
/// out
pub fn file(file: &pir::File) -> Partial<sir::File, Error> {
    let first = match (file.commands.first(), &file.end) {
        (Some(cmd), _) => leading(cmd),
        (None, Some(end)) => end.leading(),
        (None, None) => &[][..],
    };
    let content = match file.kind {
        FileKind::Code => (file.commands.iter())
            .map(definition)
            .collect::<Partial<Vec<_>, _>>()
            .map(|defs| sir::Content::Code(defs.into_iter().flatten().collect())),
        FileKind::Sandbox => (file.commands.iter())
            .map(command)
            .collect::<Partial<Vec<_>, _>>()
            .map(sir::Content::Sandbox),
    };
    content.map(|content| sir::File {
        source: file.source.clone(),
        module_doc: module_documentation(first),
        content,
    })
}

/// `cmd` lowered if it is a definition; otherwise left out, with its error
fn definition(cmd: &pir::Command) -> Partial<Option<sir::Definition>, Error> {
    let lowered = command(cmd);
    match lowered.value {
        sir::Command::Definition(def) => Partial {
            value: Some(def),
            errors: lowered.errors,
        },
        _ => Partial {
            value: None,
            errors: lowered.errors,
        }
        .with_error(Error::CommandOutsideASandbox(CommandOutsideASandbox::new(
            cmd.span(),
        ))),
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
        (Trivia::DocComment(doc), Some(Trivia::BlankLines)) => Some(doc.lower().value),
        _ => None,
    }
}

/// documentation comment written just before a keyword
fn documentation<T>(keyword: &Token<T>) -> Option<sir::Documentation> {
    match keyword.leading().last() {
        Some(Trivia::DocComment(doc_comment)) => Some(doc_comment.lower().value),
        _ => None,
    }
}

/// `cmd` lowered: the keyword variant dropped, the documentation of a
/// definition kept
fn command(cmd: &pir::Command) -> Partial<sir::Command, Error> {
    match cmd {
        pir::Command::ExpressionDefinition { keyword, def } => expression(&def.body).map(|body| {
            sir::Command::Definition(sir::Definition::Expression(Box::new(
                sir::ExpressionDefinition {
                    doc: documentation(keyword),
                    pattern: pattern(&def.pattern),
                    ty: def.typed_by.as_ref().map(|typed_by| ty(&typed_by.ty)),
                    body,
                },
            )))
        }),
        pir::Command::TypeDefinition { keyword, def } => Partial::ok(sir::Command::Definition(
            sir::Definition::Type(Box::new(sir::TypeDefinition {
                doc: documentation(keyword),
                name: (&def.name).into(),
                ty: ty(&def.ty),
            })),
        )),
        pir::Command::Eval { expr, .. } => expression(expr).map(sir::Command::Eval),
        pir::Command::TypeOf { expr, .. } => expression(expr).map(sir::Command::TypeOf),
        pir::Command::Help { var, .. } => Partial::ok(sir::Command::Help(var.as_ref().into())),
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
        pir::Constant::Bool(b) => sir::Node::from(b).map(sir::Constant::from),
        pir::Constant::Number(n) => sir::Node::from(n).map(sir::Constant::from),
        pir::Constant::Character(c) => sir::Node::from(c).map(sir::Constant::from),
    }
}

/// `op operand` lowered, at `span`: `sir` has no operator, a `-` on a number is
/// the negative number; on anything else it is an error (003), the minus left
/// out
fn unary(
    op: &pir::expression::UnOp,
    operand: &pir::Expression,
    span: Span,
) -> Partial<sir::Expression, Error> {
    expression(operand).and_then(|operand| match (op, operand) {
        (
            pir::expression::UnOp::Minus,
            sir::Expression::Constant(Node {
                value: sir::Constant::Number { value, suffix },
                ..
            }),
        ) => Partial::<_, Error>::ok(sir::Expression::Constant(Node {
            value: sir::Constant::Number {
                value: -value,
                suffix,
            },
            span,
        })),
        (pir::expression::UnOp::Minus, operand) => {
            Partial::ok(operand).with_error(Error::WorkInProgress(WorkInProgress::new(span)))
        }
    })
}

/// `expr` lowered: the parentheses dropped, a use of a name not resolved
fn expression(expr: &pir::Expression) -> Partial<sir::Expression, Error> {
    match expr {
        pir::Expression::Variable(var) => Partial::ok(sir::Expression::Variable(var.into())),
        pir::Expression::Constant(c) => Partial::ok(sir::Expression::Constant(constant(c))),
        pir::Expression::Paren(paren) => expression(&paren.inner),
        pir::Expression::UnOp { op, expr } => unary(&op.value, expr, op.span() + expr.span()),
        pir::Expression::Typed { expr, ty: t, .. } => {
            expression(expr).map(|inner| sir::Expression::Typed {
                expr: Box::new(inner),
                ty: ty(t),
            })
        }
    }
}
