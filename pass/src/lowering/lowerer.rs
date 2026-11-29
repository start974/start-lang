use super::error::{CommandOutsideASandbox, WorkInProgress};
use super::{Error, Lowering};
use diagnostic::Partial;
use ir::location::{FileKind, Span, Spanned};
use ir::sir::Node;
use ir::token::{Token, Trivia};
use ir::{pir, sir};

/// its documentation and every command, in source order; in a file of code, a
/// command other than a definition is an error (002), left out
impl Lowering for pir::File {
    type Output = sir::File;

    fn lower(&self) -> Partial<sir::File, Error> {
        let file = self;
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
                .map(Lowering::lower)
                .collect::<Partial<Vec<_>, _>>()
                .map(sir::Content::Sandbox),
        };
        content.map(|content| sir::File {
            source: file.source.clone(),
            module_doc: module_documentation(first),
            content,
        })
    }
}

/// `cmd` lowered if it is a definition; otherwise left out, with its error
fn definition(cmd: &pir::Command) -> Partial<Option<sir::Definition>, Error> {
    let (lowered, errors): (_, Vec<_>) = cmd.lower().into();
    match lowered {
        sir::Command::Definition(def) => Partial::ok(Some(def)).with_errors(errors),
        _ => Partial::ok(None)
            .with_errors(errors)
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
        (Trivia::DocComment(doc), Some(Trivia::BlankLines)) => Some(super::read(doc)),
        _ => None,
    }
}

/// documentation comment written just before a keyword
fn documentation<T>(keyword: &Token<T>) -> Option<sir::Documentation> {
    match keyword.leading().last() {
        Some(Trivia::DocComment(doc_comment)) => Some(super::read(doc_comment)),
        _ => None,
    }
}

/// the keyword variant dropped, the documentation of a definition kept
impl Lowering for pir::Command {
    type Output = sir::Command;

    fn lower(&self) -> Partial<sir::Command, Error> {
        match self {
            pir::Command::ExpressionDefinition { keyword, def } => def.body.lower().map(|body| {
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
            pir::Command::Eval { expr, .. } => expr.lower().map(sir::Command::Eval),
            pir::Command::TypeOf { expr, .. } => expr.lower().map(sir::Command::TypeOf),
            pir::Command::Help { var, .. } => Partial::ok(sir::Command::Help(var.as_ref().into())),
        }
    }
}

/// the name it defines, with its span
impl Lowering for pir::Pattern {
    type Output = sir::Pattern;

    fn lower(&self) -> Partial<sir::Pattern, Error> {
        Partial::ok(pattern(self))
    }
}

fn pattern(pattern: &pir::Pattern) -> sir::Pattern {
    match pattern {
        pir::Pattern::Variable(var) => sir::Pattern::Variable(var.into()),
    }
}

/// a built-in type, or a use of a type by its name (not resolved)
impl Lowering for pir::Type {
    type Output = sir::Type;

    fn lower(&self) -> Partial<sir::Type, Error> {
        Partial::ok(ty(self))
    }
}

fn ty(ty: &pir::Type) -> sir::Type {
    match ty {
        pir::Type::Builtin(b) => sir::Type::Builtin(b.into()),
        pir::Type::Variable(var) => sir::Type::Variable(var.into()),
    }
}

/// its value, with its span
impl Lowering for pir::Constant {
    type Output = sir::Node<sir::Constant>;

    fn lower(&self) -> Partial<Self::Output, Error> {
        Partial::ok(constant(self))
    }
}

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
    operand.lower().and_then(|operand| match (op, operand) {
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

/// the parentheses dropped, a use of a name not resolved
impl Lowering for pir::Expression {
    type Output = sir::Expression;

    fn lower(&self) -> Partial<sir::Expression, Error> {
        match self {
            pir::Expression::Variable(var) => Partial::ok(sir::Expression::Variable(var.into())),
            pir::Expression::Constant(c) => Partial::ok(sir::Expression::Constant(constant(c))),
            pir::Expression::Paren(paren) => paren.inner.lower(),
            pir::Expression::UnOp { op, expr } => unary(&op.value, expr, op.span() + expr.span()),
            pir::Expression::Typed { expr, ty: t, .. } => {
                expr.lower().map(|inner| sir::Expression::Typed {
                    expr: Box::new(inner),
                    ty: ty(t),
                })
            }
        }
    }
}
