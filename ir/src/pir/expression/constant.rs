use crate::pir::printer::Pretty;
use crate::printer::{AnnotateBoolean, AnnotateCharacter, AnnotateNumber, DocBuilder};
use crate::token::{Decimal, Number};
use pretty::RcDoc;

// ============================================================================
// Constant
// ============================================================================

/// a constant as written; its token (its span, its comments) is the one of
/// the expression (`Expression::Constant`)
#[derive(Debug, Clone)]
pub enum Constant {
    /// `true`, `false`
    Bool(bool),
    /// as written: its value and its text
    Number(Number),
    /// a number with a point, as written
    Decimal(Decimal),
    Character(char),
}

impl From<bool> for Constant {
    fn from(value: bool) -> Self {
        Constant::Bool(value)
    }
}

impl From<Number> for Constant {
    fn from(value: Number) -> Self {
        Constant::Number(value)
    }
}

impl From<Decimal> for Constant {
    fn from(value: Decimal) -> Self {
        Constant::Decimal(value)
    }
}

impl From<char> for Constant {
    fn from(value: char) -> Self {
        Constant::Character(value)
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Constant
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Constant::Number(n) => n.pretty(b),
            Constant::Decimal(d) => d.pretty(b),
            Constant::Character(c) => c.pretty(b).annotate_character(),
            Constant::Bool(v) => v.pretty(b).annotate_boolean(),
        }
    }
}
