//! Printing of `lir`: a module in two sections, its definitions, a global
//! each (`global #id (* symbol *) := init`), then the values to make for
//! `main`, one per `eval` (`eval #id := expr`). Each node builds a document
//! annotated with what each piece is (`Ann`); a `Printer` lays it out and its
//! `Theme` gives each annotation its look.

use crate::lir::{Constant, Expression, Global, Module, Output};
use crate::token::printer::character;
use pretty::RcDoc;

pub use crate::common::{Plain, Pretty, Printer, Theme, item, section};

/// what a piece of `lir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the global defined, the value made: `#0.0` in `global #0.0 := …`
    DefVar,
    /// a global used in an expression
    ExprVar,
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
            Constant::Nat(n) => text(n.to_string(), Ann::Number),
            Constant::Bool(b) => text(b.to_string(), Ann::Boolean),
            Constant::Char(c) => text(character(*c), Ann::Character),
        }
    }
}

impl Pretty for Expression {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Expression::Constant(c) => c.pretty(),
            Expression::Global(id) => text(format!("#{id}"), Ann::ExprVar),
        }
    }
}

/// an item: `global #id (* symbol *) := init`
impl Pretty for Global {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let content = text(format!("#{}", self.id), Ann::DefVar)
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
        let content = text(format!("#{}", self.id), Ann::DefVar)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::{self, ExprStore as _, ModuleId, Name};
    use crate::location::SourceId;

    fn printed<P>(x: &P) -> String
    where
        P: Pretty,
    {
        Printer::from(Plain).to_string(x)
    }

    #[test]
    fn a_constant_of_each_type() {
        assert_eq!(printed(&Constant::Nat(42u8.into())), "42");
        assert_eq!(printed(&Constant::Bool(true)), "true");
        assert_eq!(printed(&Constant::Char('c')), "'c'");
        assert_eq!(printed(&Constant::Char('\'')), "'\\''");
    }

    #[test]
    fn definitions_then_main() {
        let mut ids = kir::Module::new(ModuleId(0), SourceId::Tui(1));
        let a = ids.declare_expr("a".to_string());
        let eval = ids.declare_expr(Name::fresh());
        let module = Module {
            globals: vec![Global {
                id: a,
                symbol: "a".to_string(),
                init: Expression::Constant(Constant::Nat(3u8.into())),
            }],
            main: vec![Output {
                id: eval,
                expr: Expression::Global(a),
            }],
        };
        assert_eq!(
            printed(&module),
            "(* --- definitions --- *)\nglobal #0.0 (* a *) := 3\n\n\
             (* --- main --- *)\neval #0.1 := #0.0"
        );
    }

    #[test]
    fn a_global_of_a_previous_module_and_an_empty_main() {
        let mut previous = kir::Module::new(ModuleId(0), SourceId::Tui(1));
        let a = previous.declare_expr("a".to_string());
        let mut ids = kir::Module::new(ModuleId(1), SourceId::Tui(2));
        let b = ids.declare_expr("b".to_string());
        let module = Module {
            globals: vec![Global {
                id: b,
                symbol: "b".to_string(),
                init: Expression::Global(a),
            }],
            main: Vec::new(),
        };
        assert_eq!(
            printed(&module),
            "(* --- definitions --- *)\nglobal #1.0 (* b *) := #0.0\n\n(* --- main --- *)"
        );
    }
}
