//! Printing of `sir`: the commands in source order, one per line, keywords in
//! lowercase and no final `.`; the module documentation first, each
//! documentation on the line before its definition, written as markdown.
//! Each node builds a document annotated with what each piece is (`Ann`); a
//! `Printer` lays it out and gives each annotation its look.

use crate::builtin::{Float, Integer};
use crate::sir::{
    Command, Constant, Content, Decimal, Definition, Documentation, Expression,
    ExpressionDefinition, File, Number, Pattern, Type, TypeDefinition,
};
use crate::token::printer::character;

pub use crate::printer::{Plain, Pretty, Printer, item};

/// what a piece of `sir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the name defined: `a` in `def a := …`
    DefinitionVariable,
    /// a use in an expression, the argument of `help`
    ExpressionVariable,
    /// a type name: defined and used
    TypeVariable,
    TypeBuiltin,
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
            Constant::Bool(b) => text(b.to_string(), Ann::Boolean),
            Constant::Number(Number { value, suffix }) => {
                let suffix = suffix.map_or("", Integer::source_name);
                text(format!("{value}{suffix}"), Ann::Number)
            }
            Constant::Decimal(Decimal { value, suffix }) => {
                let suffix = suffix.map_or("", Float::source_name);
                // a point, so that it is not read as an integer
                let digits = value.to_string();
                let point = if digits.contains(['.', 'E', 'e']) {
                    ""
                } else {
                    ".0"
                };
                text(format!("{digits}{point}{suffix}"), Ann::Number)
            }
            Constant::Character(c) => text(character(*c), Ann::Character),
        }
    }
}

/// `e : T` between parentheses: `sir` keeps no parentheses, they are put back
impl Pretty for Expression {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Expression::Variable(var) => text(var.value.as_str(), Ann::ExpressionVariable),
            Expression::Constant(c) => c.value.pretty(),
            Expression::Typed { expr, ty } => text("(", Ann::Operator)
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
            Pattern::Variable(var) => text(var.value.as_str(), Ann::DefinitionVariable),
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
            Type::Builtin(b) => text(b.value.source_name(), Ann::TypeBuiltin),
            Type::Variable(var) => text(var.value.as_str(), Ann::TypeVariable),
        }
    }
}

/// `N := T`
impl Pretty for TypeDefinition {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        text(self.name.value.as_str(), Ann::TypeVariable)
            .append(Doc::space())
            .append(text(":=", Ann::Operator))
            .append(Doc::softline().append(self.ty.pretty().group()).nest(2))
    }
}

// ============================================================================
// Commands and file
// ============================================================================

/// an item: its documentation before it, then its keyword and its content
impl Pretty for Definition {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let (doc, keyword, content) = match self {
            Definition::Expression(def) => (def.doc.as_ref(), "def", def.pretty()),
            Definition::Type(def) => (def.doc.as_ref(), "type", def.pretty()),
        };
        item(
            doc.map(Pretty::pretty),
            text(keyword, Ann::Keyword),
            content,
        )
    }
}

/// an item: its keyword and its content
impl Pretty for Command {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let (keyword, content) = match self {
            Command::Definition(def) => return def.pretty(),
            Command::Eval(expr) => ("eval", expr.pretty()),
            Command::TypeOf(expr) => ("typeof", expr.pretty()),
            Command::Help(var) => ("help", text(var.value.as_str(), Ann::ExpressionVariable)),
        };
        item(None, text(keyword, Ann::Keyword), content)
    }
}

/// the module documentation and a blank line, then its definitions or its
/// commands, one per line
impl Pretty for File {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let module_doc = match &self.module_doc {
            Some(doc) => doc.pretty().append(Doc::hardline()).append(Doc::hardline()),
            None => Doc::nil(),
        };
        let items = match &self.content {
            Content::Code(defs) => {
                Doc::intersperse(defs.iter().map(Pretty::pretty), Doc::hardline())
            }
            Content::Sandbox(cmds) => {
                Doc::intersperse(cmds.iter().map(Pretty::pretty), Doc::hardline())
            }
        };
        module_doc.append(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn printed(doc: &Documentation) -> String {
        documentation(doc, ()).pretty(80).to_string()
    }

    #[test]
    fn documentation_empty_closed() {
        assert_eq!(printed(&Documentation::default()), "(***)");
    }

    #[test]
    fn documentation_each_line_on_a_line() {
        let doc = Documentation::from(vec!["a".to_string(), "b".to_string()]);
        assert_eq!(printed(&doc), "(** a\nb *)");
    }
}
