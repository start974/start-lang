//! Values: what the `vm` gives back, one per `Eval` of a module (`Values`).
//! A value has no span and no type: it keeps its shape only, as a `lir`
//! constant it is made from (`printer`). The answer of a `Help` is a result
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

impl From<&lir::Constant> for Value {
    fn from(c: &lir::Constant) -> Self {
        match c {
            lir::Constant::I8(n) => Self::I8(*n),
            lir::Constant::I16(n) => Self::I16(*n),
            lir::Constant::I32(n) => Self::I32(*n),
            lir::Constant::I64(n) => Self::I64(*n),
            lir::Constant::I128(n) => Self::I128(n.clone()),
            lir::Constant::Isize(n) => Self::Isize(*n),
            lir::Constant::U8(n) => Self::U8(*n),
            lir::Constant::U16(n) => Self::U16(*n),
            lir::Constant::U32(n) => Self::U32(*n),
            lir::Constant::U64(n) => Self::U64(*n),
            lir::Constant::U128(n) => Self::U128(n.clone()),
            lir::Constant::Usize(n) => Self::Usize(*n),
            lir::Constant::F32(n) => Self::F32(*n),
            lir::Constant::F64(n) => Self::F64(*n),
            lir::Constant::Bool(b) => Self::Bool(*b),
            lir::Constant::Character(c) => Self::Char(*c),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

/// as a constant of `tir`: its number as the builder wants it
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
