use super::error::{CommandOutsideASandbox, OutOfRange};
use super::{Error, Lowering};
use diagnostic::Partial;
use ir::builtin::Integer;
use ir::location::{FileKind, Span, Spanned};
use ir::sir::Node;
use ir::token::{Token, Trivia};
use ir::{pir, sir};
use num_bigint::BigInt;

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
                let def: sir::Definition = sir::ExpressionDefinition {
                    doc: documentation(keyword),
                    pattern: pattern(&def.pattern),
                    ty: def.typed_by.as_ref().map(|typed_by| ty(&typed_by.ty)),
                    body,
                }
                .into();
                def.into()
            }),
            pir::Command::TypeDefinition { keyword, def } => {
                let def: sir::Definition = sir::TypeDefinition {
                    doc: documentation(keyword),
                    name: (&def.name).into(),
                    ty: ty(&def.ty),
                }
                .into();
                Partial::ok(def.into())
            }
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
        match self {
            pir::Constant::Bool(b) => Partial::ok(sir::Node::from(b).map(sir::Constant::from)),
            pir::Constant::Number(n) => Partial::ok(sir::Node::from(n).map(sir::Constant::from)),
            pir::Constant::Decimal(d) => Partial::ok(sir::Node::from(d).map(sir::Constant::from)),
            pir::Constant::Character(c) => Partial::ok(sir::Node::from(c).map(sir::Constant::from)),
        }
    }
}

/// the error (004) if `value` does not fit the type of its suffix `ty`; the
/// number itself is kept
fn check(value: &BigInt, ty: Option<Integer>, span: Span) -> Partial<(), Error> {
    match ty {
        Some(ty) if !ty.holds(value) => {
            Partial::err(Error::OutOfRange(OutOfRange::new(value.clone(), ty, span)))
        }
        _ => Partial::ok(()),
    }
}

/// `node`, a number checked against its suffix
fn checked(node: Node<sir::Constant>) -> Partial<Node<sir::Constant>, Error> {
    match &node.value {
        sir::Constant::Number(sir::Number { value, suffix }) => {
            check(value, *suffix, node.span).map(|()| node)
        }
        _ => Partial::ok(node),
    }
}

/// the operand of a minus: a number is not checked yet, the minus may bring it
/// back into its type (`-128i8`)
fn operand(expr: &pir::Expression) -> Partial<sir::Expression, Error> {
    match expr {
        pir::Expression::Constant(c) => c.lower().map(sir::Expression::Constant),
        pir::Expression::Paren(paren) => operand(&paren.inner),
        expr => expr.lower(),
    }
}

/// `op operand` lowered, at `span`: `sir` has no operator, a `-` on a number is
/// the negative number, checked against its suffix, or the negative decimal; on
/// anything else it is not
/// read yet (`todo!`)
fn unary(
    op: &pir::expression::UnOp,
    operand: &pir::Expression,
    span: Span,
) -> Partial<sir::Expression, Error> {
    self::operand(operand).and_then(|operand| match (op, operand) {
        (
            pir::expression::UnOp::Minus,
            sir::Expression::Constant(Node {
                value: sir::Constant::Number(sir::Number { value, suffix }),
                ..
            }),
        ) => {
            // the negative number is what is checked: `-128i8` fits `i8`
            let value = -value;
            check(&value, suffix, span).map(|()| {
                sir::Expression::Constant(Node {
                    value: sir::Constant::Number(sir::Number { value, suffix }),
                    span,
                })
            })
        }
        (
            pir::expression::UnOp::Minus,
            sir::Expression::Constant(Node {
                value: sir::Constant::Decimal(sir::Decimal { value, suffix }),
                ..
            }),
        ) => Partial::ok(sir::Expression::Constant(Node {
            value: sir::Constant::Decimal(sir::Decimal {
                value: -value,
                suffix,
            }),
            span,
        })),
        (pir::expression::UnOp::Minus, _) => todo!("lowering: the minus on anything but a number"),
    })
}

/// the parentheses dropped, a use of a name not resolved
impl Lowering for pir::Expression {
    type Output = sir::Expression;

    fn lower(&self) -> Partial<sir::Expression, Error> {
        match self {
            pir::Expression::Variable(var) => Partial::ok(sir::Expression::Variable(var.into())),
            pir::Expression::Constant(c) => {
                c.lower().and_then(checked).map(sir::Expression::Constant)
            }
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
