//! Printing of `pir`: the tree as it is, each token with its comments; a
//! `Paren` always prints its parentheses. Each node builds a document
//! annotated with what each piece is (`Ann`); a `Printer` lays it out and
//! gives each annotation its look.

use crate::pir::command;
use crate::pir::expression::definition::EqDef;
use crate::pir::expression::definition::TypedBy;
use crate::pir::expression::parenthesis::{LParen, RParen};
use crate::pir::expression::{Colon, UnOp};
use crate::pir::file::EndOfInput;
use crate::pir::{
    Command, Constant, Expression, ExpressionDefinition, File, Pattern, Type, TypeDefinition,
};
use crate::token::printer::{character, comment, documentation};
use crate::token::{Token, Trivia};

pub use crate::printer::{Plain, Pretty, Printer};

/// what a piece of `pir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the name defined: `a` in `def a := …`
    DefinitionVariable,
    /// a use in an expression, the argument of `Help`
    ExpressionVariable,
    /// a type name: defined and used
    TypeVariable,
    TypeBuiltin,
    Number,
    Character,
    Boolean,
    /// `(* … *)`, the delimiters too
    Comment,
    /// `(** … *)`, the delimiters too
    Documentation,
}

pub type Doc<'a> = pretty::RcDoc<'a, Ann>;

// ============================================================================
// Pieces
// ============================================================================

/// `text` annotated by `ann`
fn text<'a>(text: impl Into<std::borrow::Cow<'a, str>>, ann: Ann) -> Doc<'a> {
    Doc::text(text).annotate(ann)
}

/// a comment or a documentation comment; blank lines are nothing
fn trivia(item: &Trivia) -> Doc<'_> {
    match item {
        Trivia::Comment(c) => comment("(*", &c.0, Ann::Comment),
        Trivia::DocComment(d) => documentation(d, Ann::Documentation),
        Trivia::BlankLines => Doc::nil(),
    }
}

/// the comments and blank lines before `token`, alone
fn leading<T>(token: &Token<T>) -> Doc<'_> {
    let mut last_is_comment = false;
    let mut doc = Doc::nil();
    for item in token.leading() {
        if last_is_comment {
            doc = doc.append(Doc::hardline());
        }
        match item {
            Trivia::BlankLines => {
                doc = doc.append(Doc::hardline());
                last_is_comment = false;
            }
            comment => {
                doc = doc.append(trivia(comment));
                last_is_comment = true;
            }
        }
    }
    doc
}

/// `token`: the comments before, `value`, the comments after; `end_line`: a
/// break after a comment
fn token<'a, T>(token: &'a Token<T>, value: Doc<'a>, end_line: bool) -> Doc<'a> {
    leading(token)
        .append(match token.leading().last() {
            Some(Trivia::DocComment(_)) => Doc::hardline(),
            Some(Trivia::Comment(_)) if end_line => Doc::line(),
            Some(Trivia::Comment(_)) => Doc::line_(),
            _ => Doc::nil(),
        })
        .append(value)
        .append(token.trailing().iter().fold(Doc::nil(), |doc, item| {
            doc.append(Doc::space()).append(trivia(item))
        }))
}

/// a token whose value is a node of `pir`
fn node<T>(t: &Token<T>) -> Doc<'_>
where
    T: Pretty<Ann = Ann>,
{
    token(t, t.value.pretty(), true)
}

/// a name written `name`, annotated by `ann`
fn name(var: &Token<String>, ann: Ann) -> Doc<'_> {
    token(var, text(var.value.as_str(), ann), true)
}

// ============================================================================
// Keywords and operators
// ============================================================================

impl Pretty for command::Definition {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text("def", Ann::Keyword)
    }
}

impl Pretty for command::Type {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text("type", Ann::Keyword)
    }
}

impl Pretty for command::Eval {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(crate::token::Symbol::Eval.to_string(), Ann::Keyword)
    }
}

impl Pretty for command::Check {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(crate::token::Symbol::Check.to_string(), Ann::Keyword)
    }
}

impl Pretty for command::Help {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(crate::token::Symbol::Help.to_string(), Ann::Keyword)
    }
}

impl Pretty for EqDef {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(":=", Ann::Operator)
    }
}

impl Pretty for Colon {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(":", Ann::Operator)
    }
}

impl Pretty for UnOp {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            UnOp::Minus => text("-", Ann::Operator),
        }
    }
}

impl Pretty for LParen {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text("(", Ann::Operator)
    }
}

impl Pretty for RParen {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(")", Ann::Operator)
    }
}

impl Pretty for EndOfInput {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        Doc::nil()
    }
}

// ============================================================================
// Expressions
// ============================================================================

impl Pretty for Constant {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Constant::Number(n) => token(n, text(n.value.text.as_str(), Ann::Number), true),
            Constant::Decimal(d) => token(d, text(d.value.text.as_str(), Ann::Number), true),
            Constant::Character(c) => token(c, text(character(c.value), Ann::Character), true),
            Constant::Bool(b) => token(b, text(b.value.to_string(), Ann::Boolean), true),
        }
    }
}

impl Pretty for Expression {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Expression::Variable(var) => name(var, Ann::ExpressionVariable),
            Expression::Constant(constant) => constant.pretty(),
            Expression::Paren(paren) => Doc::nil()
                .append(node(&paren.l_paren))
                .append(paren.inner.pretty())
                .append(node(&paren.r_paren)),
            Expression::UnOp { op, expr } => Doc::nil()
                .append(node(op))
                .append(Doc::space())
                .append(expr.pretty()),
            Expression::Typed { expr, colon, ty } => Doc::nil()
                .append(expr.pretty())
                .append(Doc::space())
                .append(node(colon))
                .append(Doc::space())
                .append(ty.pretty())
                .group(),
        }
    }
}

impl Pretty for Pattern {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Pattern::Variable(var) => name(var, Ann::DefinitionVariable),
        }
    }
}

impl Pretty for TypedBy {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        Doc::nil()
            .append(node(&self.colon))
            .append(Doc::softline())
            .append(self.ty.pretty())
    }
}

impl Pretty for ExpressionDefinition {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let doc_typed_by = match &self.typed_by {
            Some(typed_by) => Doc::softline().append(typed_by.pretty()).group().nest(2),
            None => Doc::nil(),
        };
        let doc_body = Doc::softline().append(self.body.pretty().group());

        Doc::nil()
            .append(self.pattern.pretty().append(doc_typed_by))
            .append(Doc::space())
            .append(node(&self.eq_def))
            .append(doc_body)
    }
}

// ============================================================================
// Types
// ============================================================================

impl Pretty for Type {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Type::Variable(var) => name(var, Ann::TypeVariable),
            Type::Builtin(b) => token(b, text(b.value.source_name(), Ann::TypeBuiltin), true),
        }
    }
}

impl Pretty for TypeDefinition {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let doc_ty = Doc::softline().append(self.ty.pretty().group()).nest(2);
        Doc::nil()
            .append(name(&self.name, Ann::TypeVariable))
            .append(Doc::space())
            .append(node(&self.eq_def))
            .append(doc_ty)
    }
}

// ============================================================================
// Commands and file
// ============================================================================

impl Pretty for Command {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let (doc_keyword, doc_content) = match self {
            Command::ExpressionDefinition { keyword, def } => (node(keyword), def.pretty()),
            Command::TypeDefinition { keyword, def } => (node(keyword), def.pretty()),
            Command::Eval { keyword, expr } => (node(keyword), expr.pretty()),
            Command::TypeOf { keyword, expr } => (node(keyword), expr.pretty()),
            Command::Help { keyword, var } => (node(keyword), name(var, Ann::ExpressionVariable)),
        };
        Doc::nil()
            .append(doc_keyword)
            .append(Doc::softline())
            .append(doc_content.nest(2))
            .group()
    }
}

impl Pretty for File {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let end = match &self.end {
            // the comments before the end on their own line, as a command
            Some(end) if end.has_comment() && !self.commands.is_empty() => {
                Doc::line().append(node(end))
            }
            Some(end) => node(end),
            None => Doc::nil(),
        };
        Doc::intersperse(self.commands.iter().map(Pretty::pretty), Doc::line()).append(end)
    }
}
