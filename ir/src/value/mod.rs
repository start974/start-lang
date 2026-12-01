//! Values: what the `vm` gives back, one per `Eval` of a module (`Values`).
//! A value has no span and no type: it keeps its shape only, as a `lir`
//! constant it is made from (`printer`).

pub mod printer;

use crate::lir::{self, ExprId};
use crate::printer::DocBuilder;
use crate::value::printer::{Ann, Pretty};
use pretty::RcDoc;
use std::collections::HashMap;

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
    Builder: DocBuilder<Aux, Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Self::I8(n) => n.pretty(b).annotate(Ann::Number),
            Self::I16(n) => n.pretty(b).annotate(Ann::Number),
            Self::I32(n) => n.pretty(b).annotate(Ann::Number),
            Self::I64(n) => n.pretty(b).annotate(Ann::Number),
            Self::I128(n) => n.pretty(b).annotate(Ann::Number),
            Self::Isize(n) => n.pretty(b).annotate(Ann::Number),
            Self::U8(n) => n.pretty(b).annotate(Ann::Number),
            Self::U16(n) => n.pretty(b).annotate(Ann::Number),
            Self::U32(n) => n.pretty(b).annotate(Ann::Number),
            Self::U64(n) => n.pretty(b).annotate(Ann::Number),
            Self::U128(n) => n.pretty(b).annotate(Ann::Number),
            Self::Usize(n) => n.pretty(b).annotate(Ann::Number),
            Self::F32(n) => n.pretty(b).annotate(Ann::Decimal),
            Self::F64(n) => n.pretty(b).annotate(Ann::Decimal),
            Self::Bool(v) => v.pretty(b).annotate(Ann::Boolean),
            Self::Char(c) => c.pretty(b).annotate(Ann::Character),
        }
    }
}
