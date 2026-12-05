//! Values: what the `vm` gives back, one per `Eval` of a module (`Values`).
//! A value has no span and no type: it keeps its shape only, as a `lir`
//! literal it is made from (`printer`). The answer of a `Help` is a result
//! too (`help`).

pub mod help;
pub mod printer;

use crate::lir::{self, ExprId};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateNumber, DocBuilder, Pretty,
};
use pretty::RcDoc;
use std::collections::HashMap;

pub use help::{ExprHelp, HelpType, TypeHelp};

// ============================================================================
// Value
// ============================================================================

/// a value; a floating-point number has no `Eq` (`NaN`): nor has a value
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(Box<i128>),
    Isize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(Box<u128>),
    Usize(usize),
    F32(f32),
    F64(f64),
    Bool(bool),
    Char(char),
}

// ============================================================================
// Values
// ============================================================================

/// the values of the `main` of a module: the value of each `Eval`, by its id
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Values(HashMap<ExprId, Value>);

impl Values {
    /// the value of the `Eval` `id`; panics if the module has no such `Eval`
    pub fn get(&self, id: ExprId) -> &Value {
        self.0.get(&id).expect("a value per #eval")
    }
}

impl FromIterator<(ExprId, Value)> for Values {
    fn from_iter<I: IntoIterator<Item = (ExprId, Value)>>(iter: I) -> Self {
        Values(iter.into_iter().collect())
    }
}

// ============================================================================
// Conversion
// ============================================================================

/// the value of a literal of `lir`
impl From<&lir::Literal> for Value {
    fn from(c: &lir::Literal) -> Self {
        match c {
            lir::Literal::I8(n) => Self::I8(*n),
            lir::Literal::I16(n) => Self::I16(*n),
            lir::Literal::I32(n) => Self::I32(*n),
            lir::Literal::I64(n) => Self::I64(*n),
            lir::Literal::I128(n) => Self::I128(n.clone()),
            lir::Literal::Isize(n) => Self::Isize(*n),
            lir::Literal::U8(n) => Self::U8(*n),
            lir::Literal::U16(n) => Self::U16(*n),
            lir::Literal::U32(n) => Self::U32(*n),
            lir::Literal::U64(n) => Self::U64(*n),
            lir::Literal::U128(n) => Self::U128(n.clone()),
            lir::Literal::Usize(n) => Self::Usize(*n),
            lir::Literal::F32(n) => Self::F32(*n),
            lir::Literal::F64(n) => Self::F64(*n),
            lir::Literal::Bool(b) => Self::Bool(*b),
            lir::Literal::Character(c) => Self::Char(*c),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

/// as a literal of `tir`: its number as the builder wants it
impl<Builder, Aux> Pretty<Builder, Aux> for Value
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Self::I8(n) => n.pretty(b).annotate_number(),
            Self::I16(n) => n.pretty(b).annotate_number(),
            Self::I32(n) => n.pretty(b).annotate_number(),
            Self::I64(n) => n.pretty(b).annotate_number(),
            Self::I128(n) => n.pretty(b).annotate_number(),
            Self::Isize(n) => n.pretty(b).annotate_number(),
            Self::U8(n) => n.pretty(b).annotate_number(),
            Self::U16(n) => n.pretty(b).annotate_number(),
            Self::U32(n) => n.pretty(b).annotate_number(),
            Self::U64(n) => n.pretty(b).annotate_number(),
            Self::U128(n) => n.pretty(b).annotate_number(),
            Self::Usize(n) => n.pretty(b).annotate_number(),
            Self::F32(n) => n.pretty(b).annotate_decimal(),
            Self::F64(n) => n.pretty(b).annotate_decimal(),
            Self::Bool(v) => v.pretty(b).annotate_boolean(),
            Self::Char(c) => c.pretty(b).annotate_character(),
        }
    }
}
