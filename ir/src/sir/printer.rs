//! Printing of `sir`: the commands in source order, one per line, keywords in
//! lowercase and no final `.`; the module documentation first, each
//! documentation on the line before its definition, written as markdown.
//! Each node builds a document annotated with what each piece is (`Ann`); a
//! `Printer` lays it out and gives each annotation its look.

use crate::builtin::{Float, Integer};
use crate::printer::DocBuilder;
use crate::token::printer::character as written;
use bigdecimal::BigDecimal;
use num_bigint::{BigInt, BigUint};
use pretty::RcDoc;
use std::borrow::Cow;

pub use crate::printer::{Pretty, Printer};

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
    /// a floating-point number
    Decimal,
    Character,
    Boolean,
    /// `(** … *)`, the delimiters too
    Documentation,
}

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of this IR
#[allow(non_upper_case_globals)]
pub const Plain: Plain = crate::printer::Plain::new();

// ============================================================================
// One function by annotation: what it takes, the document it builds
// ============================================================================

/// a keyword: `def`, `type`, `eval`, `typeof`, `help`
pub fn keyword<'a>(text: &'static str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Keyword)
}

/// an operator or a delimiter: `:=`, `:`, `(`, `)`
pub fn operator<'a>(text: &'static str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Operator)
}

/// the name defined
pub fn definition_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::DefinitionVariable)
}

/// a use in an expression
pub fn expression_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::ExpressionVariable)
}

/// a type name: defined and used
pub fn type_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::TypeVariable)
}

/// a builtin type
pub fn type_builtin<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::TypeBuiltin)
}

/// a character as written (`'a'`)
pub fn character<'a>(c: char) -> Doc<'a> {
    RcDoc::text(written(c)).annotate(Ann::Character)
}

/// `true` or `false`
pub fn boolean<'a>(value: bool) -> Doc<'a> {
    RcDoc::text(value.to_string()).annotate(Ann::Boolean)
}

/// a number, its digits as the builder `b` wants them, then its suffix
pub fn number<'a, B>(b: &B, value: &BigUint, suffix: Option<Integer>) -> Doc<'a>
where
    B: DocBuilder<Annot = Ann>,
{
    let suffix = suffix.map_or("", Integer::source_name);
    b.integer(&BigInt::from(value.clone()))
        .append(RcDoc::text(suffix))
        .annotate(Ann::Number)
}

/// a floating-point number, its digits as the builder `b` wants them, then
/// its suffix
pub fn decimal<'a, B>(b: &B, value: &BigDecimal, suffix: Option<Float>) -> Doc<'a>
where
    B: DocBuilder<Annot = Ann>,
{
    let suffix = suffix.map_or("", Float::source_name);
    b.decimal(value)
        .append(RcDoc::text(suffix))
        .annotate(Ann::Decimal)
}
