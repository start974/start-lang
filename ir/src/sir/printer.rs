//! Printing of `sir`: the commands in source order, one per line, keywords in
//! lowercase and no final `.`; the module documentation first, each
//! documentation on the line before its definition, written as markdown.
//! Each node builds a document annotated with what each piece is (`Ann`); a
//! `Printer` lays it out and gives each annotation its look.

use crate::builtin::{Float, Integer};
use crate::printer::DocBuilder;
use crate::token::printer::character;
use bigdecimal::BigDecimal;
use num_bigint::{BigInt, BigUint};
use pretty::RcDoc;
use std::borrow::Cow;

pub use crate::printer::{Plain, Pretty, Printer};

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

// ============================================================================
// One method by annotation: what it takes, the document it builds
// ============================================================================

/// a builder of `sir`: a method by annotation, each takes what the piece is
/// and builds its document
pub trait Builder: DocBuilder<Ann> {
    /// the keyword `def`
    fn def_keyword<'a>(&self) -> Doc<'a> {
        Self::text("def").annotate(Ann::Keyword)
    }

    /// the keyword `type`
    fn type_keyword<'a>(&self) -> Doc<'a> {
        Self::text("type").annotate(Ann::Keyword)
    }

    /// the keyword `eval`
    fn eval_keyword<'a>(&self) -> Doc<'a> {
        Self::text("eval").annotate(Ann::Keyword)
    }

    /// the keyword `typeof`
    fn typeof_keyword<'a>(&self) -> Doc<'a> {
        Self::text("typeof").annotate(Ann::Keyword)
    }

    /// the keyword `help`
    fn help_keyword<'a>(&self) -> Doc<'a> {
        Self::text("help").annotate(Ann::Keyword)
    }

    /// the opening parenthesis
    fn left_paren<'a>(&self) -> Doc<'a> {
        Self::text("(").annotate(Ann::Operator)
    }

    /// the closing parenthesis
    fn right_paren<'a>(&self) -> Doc<'a> {
        Self::text(")").annotate(Ann::Operator)
    }

    /// `:`, before a type
    fn colon<'a>(&self) -> Doc<'a> {
        Self::text(":").annotate(Ann::Operator)
    }

    /// `:=`, before a definition
    fn define<'a>(&self) -> Doc<'a> {
        Self::text(":=").annotate(Ann::Operator)
    }

    /// the name defined
    fn definition_variable<'a>(&self, text: impl Into<Cow<'a, str>>) -> Doc<'a> {
        Self::text(text).annotate(Ann::DefinitionVariable)
    }

    /// a use in an expression
    fn expression_variable<'a>(&self, text: impl Into<Cow<'a, str>>) -> Doc<'a> {
        Self::text(text).annotate(Ann::ExpressionVariable)
    }

    /// a type name: defined and used
    fn type_variable<'a>(&self, text: impl Into<Cow<'a, str>>) -> Doc<'a> {
        Self::text(text).annotate(Ann::TypeVariable)
    }

    /// a builtin type
    fn type_builtin<'a>(&self, text: impl Into<Cow<'a, str>>) -> Doc<'a> {
        Self::text(text).annotate(Ann::TypeBuiltin)
    }

    /// a character as written (`'a'`)
    fn character<'a>(&self, c: char) -> Doc<'a> {
        Self::text(character(c)).annotate(Ann::Character)
    }

    /// `true` or `false`
    fn boolean<'a>(&self, value: bool) -> Doc<'a> {
        Self::text(value.to_string()).annotate(Ann::Boolean)
    }

    /// a number, its digits as the builder wants them, then its suffix
    fn number<'a>(&self, value: &BigUint, suffix: Option<Integer>) -> Doc<'a> {
        let suffix = suffix.map_or("", Integer::source_name);
        self.integer(&BigInt::from(value.clone()))
            .append(Self::text(suffix))
            .annotate(Ann::Number)
    }

    /// a floating-point number, its digits as the builder wants them, then
    /// its suffix
    fn float<'a>(&self, value: &BigDecimal, suffix: Option<Float>) -> Doc<'a> {
        let suffix = suffix.map_or("", Float::source_name);
        self.decimal(value)
            .append(Self::text(suffix))
            .annotate(Ann::Decimal)
    }
}

impl<B> Builder for B where B: DocBuilder<Ann> {}
