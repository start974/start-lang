//! Printing of `kir`: a module, its header (`module name@id`, its
//! documentation), then three sections: its type definitions and
//! expression definitions in the order of their ids, the fresh ones `_@id`;
//! its commands, a definition placed by a `define`. A use is shown
//! `name@id`, its name taken from the program (`Names`). Each node builds a
//! document annotated with what each piece is (`Ann`); a `Printer` lays it
//! out and gives each annotation its look.

use crate::kir::Documented;
use crate::printer::{DocBuilder, WithAux};
use bigdecimal::BigDecimal;
use num_bigint::BigInt;
use pretty::RcDoc;
use std::borrow::Cow;

pub use crate::printer::{Pretty, Printer};

/// what a piece of `kir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the definition: `a@0.0` in `def a@0.0 := …`; the module in its header
    DefinitionVariable,
    /// a use in an expression, the argument of `help`
    ExpressionVariable,
    /// a type: defined and used
    TypeVariable,
    TypeBuiltin,
    Number,
    /// a floating-point number
    Decimal,
    Character,
    Boolean,
    /// `(** … *)`, the delimiters too
    Documentation,
    /// the title of a section, `(* left out *)`
    Comment,
    /// a node in error, `<error>`
    Error,
}

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of `kir`
pub const PLAIN: Plain = crate::printer::Plain::new();

// ============================================================================
// In
// ============================================================================

/// `value`, to print with `names`: a use only has the id of its definition,
/// its name is there. The builder it gives to `value` carries them
/// (`DocBuilder::with_aux`)
pub struct In<'a, T, Program>
where
    Program: ?Sized,
{
    pub value: &'a T,
    pub names: &'a Program,
}

impl<'n, T, Program, Builder> Pretty<Builder> for In<'n, T, Program>
where
    T: for<'b> Pretty<WithAux<&'b Builder, &'n Program>, &'n Program>,
    Program: ?Sized,
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        self.value.pretty(&b.with_aux(self.names))
    }
}

// ============================================================================
// One function by annotation: what it takes, the document it builds
// ============================================================================

/// a keyword: `def`, `type`, `eval`, `typeof`, `help`, `module`, …
pub fn keyword<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Keyword)
}

/// an operator or a delimiter: `:=`, `:`, `(`, `)`
pub fn operator<'a>(text: &'static str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Operator)
}

/// the definition: its name, `a@0.0`; the module in its header
pub fn definition_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::DefinitionVariable)
}

/// a use in an expression
pub fn expression_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::ExpressionVariable)
}

/// a type: defined and used
pub fn type_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::TypeVariable)
}

/// a builtin type
pub fn type_builtin<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::TypeBuiltin)
}

/// the title of a section, `(* left out *)`
pub fn comment<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Comment)
}

/// a node in error, `<error>`
pub fn error<'a>() -> Doc<'a> {
    RcDoc::text("<error>").annotate(Ann::Error)
}

/// `true` or `false`
pub fn boolean<'a>(value: bool) -> Doc<'a> {
    RcDoc::text(value.to_string()).annotate(Ann::Boolean)
}

/// a character as written (`'a'`)
pub fn character<'a, B, Aux>(_: &B, c: char) -> Doc<'a>
where
    B: DocBuilder<Aux, Annot = Ann>,
{
    B::character(c).annotate(Ann::Character)
}

/// an integer, its digits as the builder `b` wants them, then the type it is
/// written in (`i8`, nothing for a number without type)
pub fn number<'a, B, Aux>(b: &B, value: &BigInt, suffix: &'static str) -> Doc<'a>
where
    B: DocBuilder<Aux, Annot = Ann>,
{
    b.integer(value)
        .append(RcDoc::text(suffix))
        .annotate(Ann::Number)
}

/// a floating-point number, its digits as the builder `b` wants them, then
/// the type it is written in (`f32`, nothing for a decimal without type)
pub fn decimal<'a, B, Aux>(b: &B, value: &BigDecimal, suffix: &'static str) -> Doc<'a>
where
    B: DocBuilder<Aux, Annot = Ann>,
{
    b.decimal(value)
        .append(RcDoc::text(suffix))
        .annotate(Ann::Decimal)
}

/// the documentation of a definition, if it has one
pub(crate) fn doc_of(def: &impl Documented) -> Option<Doc<'_>> {
    let doc = def.doc();
    (!doc.is_empty()).then(|| doc.doc_comment(Ann::Documentation))
}
