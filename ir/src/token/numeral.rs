//! A number as written: its value, its suffix and its text (`Number`, `Decimal`).

use crate::builtin::{Float, Integer};
use crate::printer::{AnnotateNumber, DocBuilder, Pretty};
use bigdecimal::BigDecimal;
use num_bigint::BigUint;
use pretty::RcDoc;

// ============================================================================
// Numeral
// ============================================================================

/// a number as written: its value, the type written after its digits (its
/// suffix) and its text; `Number` for an integer, `Decimal` for a number with
/// a point
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numeral<V, T> {
    pub value: V,
    /// the type written after the digits (`42u8`, `1.5f32`)
    pub suffix: Option<T>,
    /// as written, base prefix, `_` and suffix kept: `1_000`, `0x2A`, `1_0.5f32`
    pub text: String,
}

/// as written
impl<V, T> std::fmt::Display for Numeral<V, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

/// an integer as written: its value is exact, a type is given by its suffix
pub type Number = Numeral<BigUint, Integer>;

/// a number with a point as written (`1.5`, `1_000.25e-3f32`): its value is
/// exact, rounded once the type is known
pub type Decimal = Numeral<BigDecimal, Float>;

// ============================================================================
// Printing
// ============================================================================

/// its text as written, annotated as a number
impl<V, T, Builder> Pretty<Builder> for Numeral<V, T>
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateNumber<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self.text.as_str()).annotate_number()
    }
}
