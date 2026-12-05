use super::error::{DecimalOutOfRange, MainMoreThanOnce, OutOfRange};
use super::{Error, Lowering};
use diagnostic::Partial;
use ir::builtin::Integer;
use ir::location::{Span, Spanned};
use ir::sir::Node;
use ir::token::{Token, Trivia};
use ir::{kir, pir, sir};
use num_bigint::BigInt;

// ===========================================================================
// File
// ===========================================================================

/// a file of code or a sandbox, each as its own kind
impl Lowering for pir::File {
    type Output = sir::File;

    fn lower(&self) -> Partial<sir::File, Error> {
        match self {
            pir::File::Code(file) => file.lower(),
            pir::File::Sandbox(file) => file.lower(),
        }
    }
}

/// its documentation, its definitions and its `main`; a `main` after the first one is an
/// error (004), left out
impl Lowering for pir::FileCode {
    type Output = sir::File;

    fn lower(&self) -> Partial<sir::File, Error> {
        let first = match (self.commands.first(), &self.end) {
            (Some(cmd), _) => cmd.leading(),
            (None, Some(end)) => end.leading(),
            (None, None) => &[][..],
        };
        let mut code = sir::Code::default();
        let mut errors = Vec::new();
        self.commands.iter().for_each(|cmd| match cmd {
            pir::file::code::Command::Definition(def) => {
                let (lowered, errs): (_, Vec<_>) = def.lower().into();
                code.definitions.push(lowered);
                errors.extend(errs);
            }
            pir::file::code::Command::Main(main) => {
                let (lowered, errs): (_, Vec<_>) = main.lower().into();
                errors.extend(errs);
                match code.main {
                    None => code.main = Some(lowered),
                    Some(_) => {
                        errors.push(Error::MainMoreThanOnce(MainMoreThanOnce::new(main.span())))
                    }
                }
            }
        });
        Partial::ok(sir::File {
            source: self.source.clone(),
            module_doc: module_documentation(first),
            content: sir::Content::Code(code),
        })
        .with_errors(errors)
    }
}

/// its documentation and its commands, in source order
impl Lowering for pir::FileSandbox {
    type Output = sir::File;

    fn lower(&self) -> Partial<sir::File, Error> {
        let first = match (self.commands.first(), &self.end) {
            (Some(cmd), _) => cmd.leading(),
            (None, Some(end)) => end.leading(),
            (None, None) => &[][..],
        };
        (self.commands.iter())
            .map(Lowering::lower)
            .collect::<Partial<Vec<_>, _>>()
            .map(|commands| sir::Content::Sandbox(sir::Sandbox { commands }))
            .map(|content| sir::File {
                source: self.source.clone(),
                module_doc: module_documentation(first),
                content,
            })
    }
}

/// the first documentation comment of the file, if a blank line follows it
fn module_documentation(leading: &[Trivia]) -> Option<sir::Documentation> {
    let first = leading
        .iter()
        .position(|item| matches!(item, Trivia::DocComment(_)))?;
    match (&leading[first], leading.get(first + 1)) {
        (Trivia::DocComment(doc), Some(Trivia::BlankLines(_))) => Some(doc.lower().get()),
        _ => None,
    }
}

/// documentation comment written just before a keyword
fn documentation<T>(keyword: &Token<T>) -> Option<sir::Documentation> {
    match keyword.leading().last() {
        Some(Trivia::DocComment(doc_comment)) => Some(doc_comment.lower().get()),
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
            pir::Command::Query(query) => query.lower().map(sir::Command::from),
            pir::Command::Definition(def) => def.lower().map(sir::Command::from),
        }
    }
}

// ===========================================================================
// Query
// ===========================================================================

/// the keyword dropped, its expression or its name kept
impl Lowering for pir::Query {
    type Output = sir::Query;

    fn lower(&self) -> Partial<sir::Query, Error> {
        match self {
            pir::Query::Eval { expr, .. } => expr.lower().map(sir::Query::Eval),
            pir::Query::Check { expr, .. } => expr.lower().map(sir::Query::TypeOf),
            pir::Query::Help { var, .. } => {
                let name = Node::from(var.as_ref()).map(String::from);
                Partial::ok(sir::Query::Help(name))
            }
        }
    }
}

// ===========================================================================
// Main
// ===========================================================================

/// `main : u8 := e`: its keyword's span, its type and its body, with the documentation
/// before the keyword; the parser only gives `u8`, the type checking will check it
impl Lowering for pir::Main {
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

/// a `def` or a `type`, its documentation the one before its keyword
impl Lowering for pir::Definition {
    type Output = sir::Definition;

    fn lower(&self) -> Partial<sir::Definition, Error> {
        match self {
            pir::Definition::Expression {
                keyword,
                definition,
            } => {
                let doc = documentation(keyword);
                let pattern = pattern(&definition.pattern);
                let ty = (definition.typed_by.as_ref()).map(|typed_by| ty(&typed_by.ty));
                definition.body.lower().map(|body| {
                    sir::definition::Expression {
                        doc,
                        pattern,
                        ty,
                        body,
                    }
                    .into()
                })
            }
            pir::Definition::Type {
                keyword,
                definition,
            } => {
                let doc = documentation(keyword);
                let name = Node::from(&definition.name).map(String::from);
                let ty = ty(&definition.ty);
                Partial::ok(sir::definition::Type { doc, name, ty }.into())
            }
        }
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
// Literal
// ===========================================================================

/// its value, with its span
impl Lowering for Token<pir::Literal> {
    type Output = sir::Node<sir::Literal>;

    fn lower(&self) -> Partial<Self::Output, Error> {
        Partial::ok(Node::from(self).map(|literal| match literal {
            pir::Literal::Bool(b) => sir::Literal::from(b),
            pir::Literal::Number(n) => sir::Literal::from(n),
            pir::Literal::Decimal(d) => sir::Literal::from(d),
            pir::Literal::Character(c) => sir::Literal::from(c),
        }))
    }
}

/// the error (002) if `value` does not fit the type of its suffix `ty`; the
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
fn checked(node: Node<sir::Literal>) -> Partial<Node<sir::Literal>, Error> {
    match &node.value {
        sir::Literal::Number(sir::Number { value, suffix }) => {
            check(&BigInt::from(value.clone()), *suffix, node.span).map(|()| node)
        }
        sir::Literal::Decimal(sir::Decimal {
            value,
            suffix: Some(ty),
        }) if kir::Literal::decimal(value, *ty).is_none() => Partial::err(
            Error::DecimalOutOfRange(DecimalOutOfRange::new(value.clone(), *ty, node.span)),
        )
        .map(|()| node),
        sir::Literal::Bool(_) | sir::Literal::Decimal(_) | sir::Literal::Character(_) => {
            Partial::ok(node)
        }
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
            pir::Expression::Literal(c) => {
                c.lower().and_then(checked).map(sir::Expression::Literal)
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
