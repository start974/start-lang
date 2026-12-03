use super::error::{CommandOutsideASandbox, DecimalOutOfRange, OutOfRange};
use super::{Error, Lowering};
use diagnostic::Partial;
use ir::builtin::Integer;
use ir::location::{FileKind, Span, Spanned};
use ir::sir::Node;
use ir::token::{Token, Trivia};
use ir::{kir, pir, sir};
use num_bigint::BigInt;

// ===========================================================================
// File
// ===========================================================================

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
        pir::Command::Main(command) => command.keyword.leading(),
        pir::Command::ExpressionDefinition(command) => command.keyword.leading(),
        pir::Command::TypeDefinition(command) => command.keyword.leading(),
        pir::Command::Eval(command) => command.keyword.leading(),
        pir::Command::TypeOf(command) => command.keyword.leading(),
        pir::Command::Help(command) => command.keyword.leading(),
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

// ===========================================================================
// Command
// ===========================================================================

/// the keyword variant dropped, the documentation of a definition kept
impl Lowering for pir::Command {
    type Output = sir::Command;

    fn lower(&self) -> Partial<sir::Command, Error> {
        match self {
            // TODO(main): lower `main : u8 := e`, an error in a sandbox (TODO.md, To do 5)
            pir::Command::Main(_) => todo!("lowering of main"),
            pir::Command::ExpressionDefinition(def) => def.lower().map(sir::Command::from),
            pir::Command::TypeDefinition(def) => def.lower().map(sir::Command::from),
            pir::Command::Eval(eval) => eval.expr.lower().map(sir::Command::Eval),
            pir::Command::TypeOf(check) => check.expr.lower().map(sir::Command::TypeOf),
            pir::Command::Help(help) => {
                let name = Node::from(help.var.as_ref()).map(String::from);
                Partial::ok(sir::Command::Help(name))
            }
        }
    }
}

// ===========================================================================
// Definition
// ===========================================================================

/// `def` and its documentation, the one before its keyword
impl Lowering for pir::command::Definition {
    type Output = sir::Definition;

    fn lower(&self) -> Partial<sir::Definition, Error> {
        let doc = documentation(&self.keyword);
        let pattern = pattern(&self.def.pattern);
        let ty = (self.def.typed_by.as_ref()).map(|typed_by| ty(&typed_by.ty));
        self.def.body.lower().map(|body| {
            sir::ExpressionDefinition {
                doc,
                pattern,
                ty,
                body,
            }
            .into()
        })
    }
}

// ===========================================================================
// Type definition
// ===========================================================================

/// `type` and its documentation, the one before its keyword
impl Lowering for pir::command::Type {
    type Output = sir::Definition;

    fn lower(&self) -> Partial<sir::Definition, Error> {
        let doc = documentation(&self.keyword);
        let name = Node::from(&self.def.name).map(String::from);
        let ty = ty(&self.def.ty);
        Partial::ok(sir::TypeDefinition { doc, name, ty }.into())
    }
}

// ===========================================================================
// Pattern
// ===========================================================================

/// the name it defines, with its span
impl Lowering for pir::Pattern {
    type Output = sir::Pattern;

    fn lower(&self) -> Partial<sir::Pattern, Error> {
        Partial::ok(pattern(self))
    }
}

fn pattern(pattern: &pir::Pattern) -> sir::Pattern {
    match pattern {
        pir::Pattern::Variable(var) => sir::Pattern::Variable(Node::from(var).map(String::from)),
    }
}

// ===========================================================================
// Type
// ===========================================================================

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
        pir::Type::Variable(var) => sir::Type::Variable(Node::from(var).map(String::from)),
    }
}

// ===========================================================================
// Constant
// ===========================================================================

/// its value, with its span
impl Lowering for Token<pir::Constant> {
    type Output = sir::Node<sir::Constant>;

    fn lower(&self) -> Partial<Self::Output, Error> {
        Partial::ok(Node::from(self).map(|constant| match constant {
            pir::Constant::Bool(b) => sir::Constant::from(b),
            pir::Constant::Number(n) => sir::Constant::from(n),
            pir::Constant::Decimal(d) => sir::Constant::from(d),
            pir::Constant::Character(c) => sir::Constant::from(c),
        }))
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
            check(&BigInt::from(value.clone()), *suffix, node.span).map(|()| node)
        }
        sir::Constant::Decimal(sir::Decimal {
            value,
            suffix: Some(ty),
        }) if kir::Constant::decimal(value, *ty).is_none() => Partial::err(
            Error::DecimalOutOfRange(DecimalOutOfRange::new(value.clone(), *ty, node.span)),
        )
        .map(|()| node),
        _ => Partial::ok(node),
    }
}

// ===========================================================================
// Expression
// ===========================================================================

/// the parentheses dropped, a use of a name not resolved
impl Lowering for pir::Expression {
    type Output = sir::Expression;

    fn lower(&self) -> Partial<sir::Expression, Error> {
        match self {
            pir::Expression::Variable(var) => {
                Partial::ok(sir::Expression::Variable(Node::from(var).map(String::from)))
            }
            pir::Expression::Constant(c) => {
                c.lower().and_then(checked).map(sir::Expression::Constant)
            }
            pir::Expression::Paren(paren) => paren.inner.lower(),
            pir::Expression::Typed { expr, ty: t, .. } => {
                expr.lower().map(|inner| sir::Expression::Typed {
                    expr: Box::new(inner),
                    ty: ty(t),
                })
            }
        }
    }
}
