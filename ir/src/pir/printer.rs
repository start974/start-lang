//! Printing of `pir`: the tree as it is, each token with its comments; a
//! `Paren` always prints its parentheses. Each node builds a document
//! annotated with what each piece is (`Ann`); a `Printer` lays it out and
//! gives each annotation its look.

use crate::printer::DocBuilder;
use crate::token::{Token, Trivia};
use pretty::RcDoc;
use std::borrow::Cow;

pub use crate::printer::{Pretty, Printer};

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

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of `pir`
pub const PLAIN: Plain = crate::printer::Plain::new();

// ============================================================================
// One function by annotation: what it takes, the document it builds
// ============================================================================

/// a keyword: `def`, `type`, `#eval`, `#check`, `#help`
pub fn keyword<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Keyword)
}

/// an operator or a delimiter: `:=`, `:`, `(`, `)`
pub fn operator<'a>(text: &'static str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Operator)
}

/// a number as written
pub fn number<'a>(text: &'a str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Number)
}

/// a type name, a builtin type
pub fn type_builtin<'a>(text: &'a str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::TypeBuiltin)
}

// ============================================================================
// Tokens: a node with its comments
// ============================================================================

/// a comment or a documentation comment; blank lines are nothing
fn trivia(item: &Trivia) -> Doc<'_> {
    match item {
        Trivia::Comment(c) => c.pretty_as(Ann::Comment),
        Trivia::DocComment(d) => d.pretty_as(Ann::Documentation),
        Trivia::BlankLines => RcDoc::nil(),
    }
}

/// the comments and blank lines before `token`, alone
fn leading<T>(token: &Token<T>) -> Doc<'_> {
    let mut last_is_comment = false;
    let mut doc = RcDoc::nil();
    for item in token.leading() {
        if last_is_comment {
            doc = doc.append(RcDoc::hardline());
        }
        match item {
            Trivia::BlankLines => {
                doc = doc.append(RcDoc::hardline());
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
pub(crate) fn token<'a, T>(token: &'a Token<T>, value: Doc<'a>, end_line: bool) -> Doc<'a> {
    leading(token)
        .append(match token.leading().last() {
            Some(Trivia::DocComment(_)) => RcDoc::hardline(),
            Some(Trivia::Comment(_)) if end_line => RcDoc::line(),
            Some(Trivia::Comment(_)) => RcDoc::line_(),
            _ => RcDoc::nil(),
        })
        .append(value)
        .append(token.trailing().iter().fold(RcDoc::nil(), |doc, item| {
            doc.append(RcDoc::space()).append(trivia(item))
        }))
}

/// a token whose value is a node of `pir`
pub(crate) fn node<'a, B, T>(b: &B, t: &'a Token<T>) -> Doc<'a>
where
    B: DocBuilder<Annot = Ann>,
    T: Pretty<B>,
{
    token(t, t.value.pretty(b), true)
}

/// a name written `name`, annotated by `ann`
pub(crate) fn name(var: &Token<String>, ann: Ann) -> Doc<'_> {
    token(var, RcDoc::text(var.value.as_str()).annotate(ann), true)
}
