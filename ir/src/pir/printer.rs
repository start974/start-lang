//! Printing of `pir`: the tree as it is, each token with its comments; a
//! `Paren` always prints its parentheses. Each node builds a document
//! annotated with what each piece is (`Ann`); a `Printer` lays it out and its
//! `Theme` gives each annotation its look.

use crate::pir::command::keyword::*;
use crate::pir::expression::definition::TypedBy;
use crate::pir::file::EndOfInput;
use crate::pir::operator::{Colon, Dot, EqDef, LParen, RParen};
use crate::pir::{
    Command, CommandKind, Constant, Expression, ExpressionDefinition, File, Pattern, Type,
    TypeDefinition,
};
use crate::token::printer::character;
use crate::token::{Token, Trivia};
use num_bigint::BigUint;

pub use crate::common::{Pretty, Printer, Theme};

/// what a piece of `pir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the name defined: `a` in `Def a := …`
    DefVar,
    /// a use in an expression, the argument of `Help`
    ExprVar,
    /// a type name: defined and used
    TyVar,
    BuiltinType,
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

/// `open` the lines `*)`, annotated by `ann`
fn comment<'a>(open: &'static str, lines: &'a [String], ann: Ann) -> Doc<'a> {
    text(open, ann)
        .append(Doc::space())
        .append(
            Doc::intersperse(
                lines.iter().map(|line| text(line.as_str(), ann)),
                Doc::hardline(),
            )
            .group(),
        )
        .append(Doc::space())
        .append(text("*)", ann))
        .group()
}

/// a comment or a documentation comment; blank lines are nothing
fn trivia(item: &Trivia) -> Doc<'_> {
    match item {
        Trivia::Comment(c) => comment("(*", &c.0, Ann::Comment),
        Trivia::DocComment(d) => comment("(**", &d.0, Ann::Documentation),
        Trivia::BlankLines => Doc::nil(),
    }
}

/// the comments and blank lines before `token`, alone
fn leading<T>(token: &Token<T>) -> Doc<'_> {
    let mut last_is_comment = false;
    let mut doc = Doc::nil();
    for item in &token.leading {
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
        .append(match token.leading.last() {
            Some(Trivia::DocComment(_)) => Doc::hardline(),
            Some(Trivia::Comment(_)) if end_line => Doc::line(),
            Some(Trivia::Comment(_)) => Doc::line_(),
            _ => Doc::nil(),
        })
        .append(value)
        .append(token.trailing.iter().fold(Doc::nil(), |doc, item| {
            doc.append(Doc::space()).append(trivia(item))
        }))
}

/// a token whose value is a node of `pir`
fn node<T: Pretty<Ann = Ann>>(t: &Token<T>) -> Doc<'_> {
    token(t, t.value.pretty(), true)
}

/// a name written `name`, annotated by `ann`
fn name(var: &Token<String>, ann: Ann) -> Doc<'_> {
    token(var, text(var.value.as_str(), ann), true)
}

/// `n`, its digits by three: `42_000`
// shortcut: a formatting decision of the printer; the written text once the
// number keeps it
fn number(n: &BigUint) -> String {
    let digits = n.to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            grouped.push('_');
        }
        grouped.push(c);
    }
    grouped.chars().rev().collect()
}

// ============================================================================
// Keywords and operators
// ============================================================================

impl Pretty for DefinitionKeyword {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            DefinitionKeyword::Def => text("Def", Ann::Keyword),
            DefinitionKeyword::Definition => text("Definition", Ann::Keyword),
        }
    }
}

impl Pretty for TypeKeyword {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            TypeKeyword::Type => text("Type", Ann::Keyword),
            TypeKeyword::Ty => text("Ty", Ann::Keyword),
        }
    }
}

impl Pretty for EvalKeyword {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            EvalKeyword::Eval => text("Eval", Ann::Keyword),
            EvalKeyword::EvalOp => text("$", Ann::Operator),
        }
    }
}

impl Pretty for TypeOfKeyword {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            TypeOfKeyword::TypeOf => text("TypeOf", Ann::Keyword),
            TypeOfKeyword::TypeOfOp => text("?:", Ann::Operator),
        }
    }
}

impl Pretty for HelpKeyword {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            HelpKeyword::Help => text("Help", Ann::Keyword),
            HelpKeyword::HelpOp => text("?", Ann::Operator),
        }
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

impl Pretty for Dot {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(".", Ann::Operator)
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
            Constant::Number(n) => token(n, text(number(&n.value), Ann::Number), true),
            Constant::Character(c) => token(c, text(character(c.value), Ann::Character), true),
            Constant::Bool(b) => token(b, text(b.value.to_string(), Ann::Boolean), true),
        }
    }
}

impl Pretty for Expression {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Expression::Variable(var) => name(var, Ann::ExprVar),
            Expression::Constant(constant) => constant.pretty(),
            Expression::Paren(paren) => Doc::nil()
                .append(node(&paren.l_paren))
                .append(paren.inner.pretty())
                .append(node(&paren.r_paren)),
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
            Pattern::Variable(var) => name(var, Ann::DefVar),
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
            Type::Variable(var) => name(var, Ann::TyVar),
            Type::Builtin(b) => token(b, text(b.value.source_name(), Ann::BuiltinType), true),
        }
    }
}

impl Pretty for TypeDefinition {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let doc_ty = Doc::softline().append(self.ty.pretty().group()).nest(2);
        Doc::nil()
            .append(name(&self.name, Ann::TyVar))
            .append(Doc::space())
            .append(node(&self.eq_def))
            .append(doc_ty)
    }
}

// ============================================================================
// Commands and file
// ============================================================================

impl Pretty for CommandKind {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let (doc_keyword, doc_content) = match self {
            CommandKind::ExpressionDefinition { keyword, def } => (node(keyword), def.pretty()),
            CommandKind::TypeDefinition { keyword, def } => (node(keyword), def.pretty()),
            CommandKind::Eval { keyword, expr } => (node(keyword), expr.pretty()),
            CommandKind::TypeOf { keyword, expr } => (node(keyword), expr.pretty()),
            CommandKind::Help { keyword, var } => (node(keyword), name(var, Ann::ExprVar)),
        };
        Doc::nil()
            .append(doc_keyword)
            .append(Doc::softline())
            .append(doc_content.nest(2))
    }
}

impl Pretty for Command {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        Doc::nil()
            .append(self.kind.pretty())
            .append(if self.dot.has_comment() {
                Doc::line()
            } else {
                Doc::nil()
            })
            .append(token(&self.dot, self.dot.value.pretty(), false))
            .group()
    }
}

impl Pretty for File {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        Doc::intersperse(self.commands.iter().map(Pretty::pretty), Doc::line()).append(match &self
            .end
        {
            Some(end) => node(end),
            None => Doc::nil(),
        })
    }
}
