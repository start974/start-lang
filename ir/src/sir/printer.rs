//! Printing of `sir`: the commands in source order, one per line, keywords in
//! lowercase and no final `.`; the module documentation first, each
//! documentation on the line before its definition, written as markdown.
//! Each node builds a document annotated with what each piece is (`Ann`); a
//! `Printer` lays it out and its `Theme` gives each annotation its look.

use crate::sir::expression::ExpressionKind;
use crate::sir::{
    Command, CommandKind, Constant, Documentation, Expression, ExpressionDefinition, File, Pattern,
    Type, TypeDefinition,
};
use crate::token::printer::character;

pub use crate::common::{Plain, Pretty, Printer, Theme, item};

/// what a piece of `sir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the name defined: `a` in `def a := …`
    DefVar,
    /// a use in an expression, the argument of `help`
    ExprVar,
    /// a type name: defined and used
    TyVar,
    BuiltinType,
    Number,
    Character,
    Boolean,
    /// `(** … *)`, the delimiters too
    Documentation,
}

pub type Doc<'a> = pretty::RcDoc<'a, Ann>;

/// `text` annotated by `ann`
fn text<'a>(text: impl Into<std::borrow::Cow<'a, str>>, ann: Ann) -> Doc<'a> {
    Doc::text(text).annotate(ann)
}

/// `(** markdown *)`, a line of the markdown on a line of its own; `(***)`
/// when empty; annotated by `ann` (shared with `kir`)
pub(crate) fn documentation<'a, A>(doc: &'a Documentation, ann: A) -> pretty::RcDoc<'a, A>
where
    A: Copy,
{
    if doc.is_empty() {
        return pretty::RcDoc::text("(***)").annotate(ann);
    }
    pretty::RcDoc::text("(** ")
        .append(pretty::RcDoc::intersperse(
            doc.lines().into_iter().map(pretty::RcDoc::text),
            pretty::RcDoc::hardline(),
        ))
        .append(pretty::RcDoc::text(" *)"))
        .annotate(ann)
}

impl Pretty for Documentation {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        documentation(self, Ann::Documentation)
    }
}

// ============================================================================
// Expressions
// ============================================================================

impl Pretty for Constant {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Constant::Bool(b) => text(b.value.to_string(), Ann::Boolean),
            Constant::Number(n) => text(n.value.to_string(), Ann::Number),
            Constant::Character(c) => text(character(c.value), Ann::Character),
        }
    }
}

/// `e : T` between parentheses: `sir` keeps no parentheses, they are put back
impl Pretty for Expression {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match &self.kind {
            ExpressionKind::Variable(var) => text(var.value.as_str(), Ann::ExprVar),
            ExpressionKind::Constant(c) => c.pretty(),
            ExpressionKind::Typed { expr, ty } => text("(", Ann::Operator)
                .append(expr.pretty())
                .append(Doc::space())
                .append(text(":", Ann::Operator))
                .append(Doc::space())
                .append(ty.pretty())
                .append(text(")", Ann::Operator)),
        }
    }
}

impl Pretty for Pattern {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Pattern::Variable(var) => text(var.value.as_str(), Ann::DefVar),
        }
    }
}

/// `pattern : T := body`
impl Pretty for ExpressionDefinition {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let ty = match &self.ty {
            Some(ty) => Doc::line()
                .append(text(":", Ann::Operator))
                .append(Doc::space())
                .append(ty.pretty())
                .nest(4)
                .group(),
            None => Doc::nil(),
        };
        self.pattern
            .pretty()
            .append(ty)
            .append(Doc::space())
            .append(text(":=", Ann::Operator))
            .append(Doc::line().append(self.body.pretty().group()).nest(2))
    }
}

// ============================================================================
// Types
// ============================================================================

impl Pretty for Type {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Type::Builtin(b) => text(b.value.source_name(), Ann::BuiltinType),
            Type::Variable(var) => text(var.value.as_str(), Ann::TyVar),
        }
    }
}

/// `N := T`
impl Pretty for TypeDefinition {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(self.name.value.as_str(), Ann::TyVar)
            .append(Doc::space())
            .append(text(":=", Ann::Operator))
            .append(Doc::softline().append(self.ty.pretty().group()).nest(2))
    }
}

// ============================================================================
// Commands and file
// ============================================================================

/// an item: the documentation of a definition before it, then its keyword
/// and its content
impl Pretty for Command {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let (doc, keyword, content) = match &self.kind {
            CommandKind::ExpressionDefinition(def) => (def.doc.as_ref(), "def", def.pretty()),
            CommandKind::TypeDefinition(def) => (def.doc.as_ref(), "type", def.pretty()),
            CommandKind::Eval(expr) => (None, "eval", expr.pretty()),
            CommandKind::TypeOf(expr) => (None, "typeof", expr.pretty()),
            CommandKind::Help(var) => (None, "help", text(var.value.as_str(), Ann::ExprVar)),
        };
        item(
            doc.map(Pretty::pretty),
            text(keyword, Ann::Keyword),
            content,
        )
    }
}

/// the module documentation and a blank line, then the commands, one per
/// line
impl Pretty for File {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let module_doc = match &self.module_doc {
            Some(doc) => doc.pretty().append(Doc::hardline()).append(Doc::hardline()),
            None => Doc::nil(),
        };
        module_doc.append(Doc::intersperse(
            self.commands.iter().map(Pretty::pretty),
            Doc::hardline(),
        ))
    }
}
