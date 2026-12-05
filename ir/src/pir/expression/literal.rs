//! The literals of `pir`: a boolean, a character, a number, a number with a point.

use crate::pir::printer::Pretty;
use crate::printer::{AnnotateBoolean, AnnotateCharacter, AnnotateNumber, DocBuilder};
use crate::token::{Decimal, Number};
use pretty::RcDoc;

// ============================================================================
// Literal
// ============================================================================

/// a literal as written; its token (its span, its comments) is the one of
/// the expression (`Expression::Literal`)
#[derive(Debug, Clone)]
pub enum Literal {
    /// `true`, `false`
    Bool(bool),
    /// as written: its value and its text
    Number(Number),
    /// a number with a point, as written
    Decimal(Decimal),
    Character(char),
}

impl From<bool> for Literal {
    fn from(value: bool) -> Self {
        Literal::Bool(value)
    }
}

impl From<Number> for Literal {
    fn from(value: Number) -> Self {
        Literal::Number(value)
    }
}

impl From<Decimal> for Literal {
    fn from(value: Decimal) -> Self {
        Literal::Decimal(value)
    }
}

impl From<char> for Literal {
    fn from(value: char) -> Self {
        Literal::Character(value)
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Literal
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Literal::Number(n) => n.pretty(b),
            Literal::Decimal(d) => d.pretty(b),
            Literal::Character(c) => c.pretty(b).annotate_character(),
            Literal::Bool(v) => v.pretty(b).annotate_boolean(),
        }
    }
}
