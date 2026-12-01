//! Printing of `lir`: a module in two sections, its definitions, a global
//! each (`global #id (* symbol *) := init`), then the values to make for
//! `main`, one per `eval` (`eval #id := expr`). Each node builds a document
//! annotated with what each piece is (`Ann`); a `Printer` lays it out and
//! gives each annotation its look.

use crate::lir::{Constant, Expression, Global, Module, Output};
use crate::token::printer::character;
use pretty::RcDoc;

pub use crate::printer::{Plain, Pretty, Printer, item, section};

/// what a piece of `lir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the global defined, the value made: `#0.0` in `global #0.0 := …`
    DefinitionVariable,
    /// a global used in an expression
    ExpressionVariable,
    Number,
    Character,
    Boolean,
    /// the symbol of a global `(* a *)`, the title of a section
    Comment,
}

pub type Doc<'a> = RcDoc<'a, Ann>;

/// `text` annotated by `ann`
fn text<'a>(text: impl Into<std::borrow::Cow<'a, str>>, ann: Ann) -> Doc<'a> {
    Doc::text(text).annotate(ann)
}

impl Pretty for Constant {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Constant::I8(n) => text(n.to_string(), Ann::Number),
            Constant::I16(n) => text(n.to_string(), Ann::Number),
            Constant::I32(n) => text(n.to_string(), Ann::Number),
            Constant::I64(n) => text(n.to_string(), Ann::Number),
            Constant::I128(n) => text(n.to_string(), Ann::Number),
            Constant::Isize(n) => text(n.to_string(), Ann::Number),
            Constant::U8(n) => text(n.to_string(), Ann::Number),
            Constant::U16(n) => text(n.to_string(), Ann::Number),
            Constant::U32(n) => text(n.to_string(), Ann::Number),
            Constant::U64(n) => text(n.to_string(), Ann::Number),
            Constant::U128(n) => text(n.to_string(), Ann::Number),
            Constant::Usize(n) => text(n.to_string(), Ann::Number),
            Constant::F32(n) => text(format!("{n:?}"), Ann::Number),
            Constant::F64(n) => text(format!("{n:?}"), Ann::Number),
            Constant::Bool(b) => text(b.to_string(), Ann::Boolean),
            Constant::Character(c) => text(character(*c), Ann::Character),
        }
    }
}

impl Pretty for Expression {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Expression::Constant(c) => c.pretty(),
            Expression::Global(id) => text(format!("#{id}"), Ann::ExpressionVariable),
        }
    }
}

/// an item: `global #id (* symbol *) := init`
impl Pretty for Global {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let content = text(format!("#{}", self.id), Ann::DefinitionVariable)
            .append(Doc::space())
            .append(text(format!("(* {} *)", self.symbol), Ann::Comment))
            .append(Doc::space())
            .append(text(":=", Ann::Operator))
            .append(Doc::line().append(self.init.pretty()).nest(2));
        item(None, text("global", Ann::Keyword), content)
    }
}

/// an item: `eval #id := expr`
impl Pretty for Output {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let content = text(format!("#{}", self.id), Ann::DefinitionVariable)
            .append(Doc::space())
            .append(text(":=", Ann::Operator))
            .append(Doc::line().append(self.expr.pretty()).nest(2));
        item(None, text("eval", Ann::Keyword), content)
    }
}

/// its sections `definitions` and `main`, a blank line between them
impl Pretty for Module {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        section(
            "definitions",
            Ann::Comment,
            self.globals.iter().map(Pretty::pretty),
        )
        .append(Doc::hardline())
        .append(Doc::hardline())
        .append(section(
            "main",
            Ann::Comment,
            self.main.iter().map(Pretty::pretty),
        ))
    }
}
