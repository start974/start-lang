//! Printing of `lir`: a module in two sections, its definitions, a global
//! each (`global #id (* symbol *) := init`), then the values to make for
//! `main`, one per `eval` (`eval #id := expr`). Each node builds a document
//! annotated with what each piece is (`Ann`); a `Printer` lays it out and
//! gives each annotation its look.

use pretty::RcDoc;
use std::borrow::Cow;

pub use crate::printer::{Pretty, Printer};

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
    /// a floating-point number
    Decimal,
    Character,
    Boolean,
    /// the symbol of a global `(* a *)`, the title of a section
    Comment,
}

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of `lir`
pub const PLAIN: Plain = crate::printer::Plain::new();

// ============================================================================
// One function by annotation: what it takes, the document it builds
// ============================================================================

/// a keyword: `global`, `eval`
pub fn keyword<'a>(text: &'static str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Keyword)
}

/// an operator: `:=`
pub fn operator<'a>(text: &'static str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Operator)
}

/// the global defined, the value made: `#0.0`
pub fn definition_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::DefinitionVariable)
}

/// a global used in an expression
pub fn expression_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::ExpressionVariable)
}

/// the symbol of a global, the title of a section
pub fn comment<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Comment)
}
