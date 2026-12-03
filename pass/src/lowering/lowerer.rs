use super::error::{
    CommandOutsideASandbox, DecimalOutOfRange, MainInASandbox, MainTwice, OutOfRange,
};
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
/// command other than a definition is an error (002), left out; in a sandbox,
/// `main` is an error (003), left out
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
            FileKind::Code => code(&file.commands).map(sir::Content::Code),
            FileKind::Sandbox => (file.commands.iter())
                .map(sandbox_command)
                .collect::<Partial<Vec<_>, _>>()
                .map(|cmds| {
                    sir::Content::Sandbox(sir::Sandbox {
                        commands: cmds.into_iter().flatten().collect(),
                    })
                }),
        };
        content.map(|content| sir::File {
            source: file.source.clone(),
            module_doc: module_documentation(first),
            content,
        })
    }
}

/// the definitions of a file of code, and its `main`; a command that is not a
/// definition (002) and a second `main` (006) are left out, with their error
fn code(commands: &[pir::Command]) -> Partial<sir::Code, Error> {
    let mut code = sir::Code::default();
    let mut errors = Vec::new();
    for cmd in commands {
        match cmd {
            pir::Command::Main(main) => {
                let (lowered, errs): (_, Vec<_>) = main.lower().into();
                errors.extend(errs);
                match code.main {
                    None => code.main = Some(lowered),
                    Some(_) => errors.push(Error::MainTwice(MainTwice::new(cmd.span()))),
                }
            }
            _ => {
                let (def, errs): (_, Vec<_>) = definition(cmd).into();
                errors.extend(errs);
                code.definitions.extend(def);
            }
        }
    }
    Partial::ok(code).with_errors(errors)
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

/// `cmd` lowered, unless it is a `main`: left out, with its error
fn sandbox_command(cmd: &pir::Command) -> Partial<Option<sir::Command>, Error> {
    match cmd {
        pir::Command::Main(_) => {
            Partial::ok(None).with_error(Error::MainInASandbox(MainInASandbox::new(cmd.span())))
        }
        _ => cmd.lower().map(Some),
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
            // a file lowers its `main` itself: a sandbox refuses it, a file of code keeps it
            pir::Command::Main(_) => unreachable!("main is lowered by its file"),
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
// Main
// ===========================================================================

/// `main : u8 := e`: its keyword's span, its type and its body, with the documentation
/// before the keyword; the parser only gives `u8`, the type checking will check it
impl Lowering for pir::command::Main {
    type Output = sir::definition::Main;

    fn lower(&self) -> Partial<sir::definition::Main, Error> {
        let doc = documentation(&self.keyword);
        let span = self.keyword.span();
        let ty = sir::Type::Builtin((&self.def.ty).into());
        self.def.body.lower().map(|body| sir::definition::Main {
            doc,
            span,
            ty,
            body,
        })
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
            sir::definition::Expression {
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
        Partial::ok(sir::definition::Type { doc, name, ty }.into())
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
