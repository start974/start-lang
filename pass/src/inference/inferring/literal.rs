//! `Infer` on a literal: its number typed, by default or as written for it.

use crate::inference::Infer;
use crate::inference::env::Env;
use crate::inference::error::{DecimalOutOfRange, Error, NumberOutOfRange};
use diagnostic::{OrError as _, Partial};
use ir::builtin::{Float, Integer, Signed, Type as BuiltinType};
use ir::kir;

// ============================================================================
// Number
// ============================================================================

/// the type of an integer written without a suffix nor a type
const INTEGER: Integer = Integer::Signed(Signed::I32);

// ============================================================================
// Decimal
// ============================================================================

/// the type of a decimal number written without a suffix nor a type
const DECIMAL: Float = Float::F32;

// ============================================================================
// Literal
// ============================================================================

/// a literal, its number typed: forward, an integer is `i32` and a decimal
/// number `f32` (the error if it does not fit); backward, it takes the type
/// written for it if it is of its kind, an integer type for an integer, a
/// floating-point type for a decimal number (the error if it does not fit),
/// another type is not for it to take: it is typed forward, the mismatch is
/// for the checking; either way a number with an error stays without type; the
/// other literals give themselves
impl Infer for kir::Node<kir::Literal> {
    type Ty = BuiltinType;

    fn infer(self, env: &Env) -> Partial<Self, Error> {
        match &self.value {
            kir::Literal::Number(_) => self.infer_as(INTEGER.into(), env),
            kir::Literal::Decimal(_) => self.infer_as(DECIMAL.into(), env),
            kir::Literal::Bool(_)
            | kir::Literal::Character(_)
            | kir::Literal::I8(_)
            | kir::Literal::I16(_)
            | kir::Literal::I32(_)
            | kir::Literal::I64(_)
            | kir::Literal::I128(_)
            | kir::Literal::Isize(_)
            | kir::Literal::U8(_)
            | kir::Literal::U16(_)
            | kir::Literal::U32(_)
            | kir::Literal::U64(_)
            | kir::Literal::U128(_)
            | kir::Literal::Usize(_)
            | kir::Literal::F32(_)
            | kir::Literal::F64(_) => Partial::ok(self),
        }
    }

    fn infer_as(self, expected: BuiltinType, env: &Env) -> Partial<Self, Error> {
        let span = self.span;
        let typed = |value| kir::Node { value, span };
        match (&self.value, expected) {
            // the error if it does not fit (002)
            (kir::Literal::Number(value), BuiltinType::Integer(ty)) => {
                kir::Literal::number(value, ty).map(typed).or_error(|| {
                    (
                        self.clone(),
                        NumberOutOfRange {
                            span,
                            value: value.clone(),
                            ty,
                        }
                        .into(),
                    )
                })
            }
            // the error if it is infinite in the type (003)
            (kir::Literal::Decimal(value), BuiltinType::Float(ty)) => {
                kir::Literal::decimal(value, ty).map(typed).or_error(|| {
                    (
                        self.clone(),
                        DecimalOutOfRange {
                            span,
                            value: value.clone(),
                            ty,
                        }
                        .into(),
                    )
                })
            }
            // not a type for it: typed forward
            _ => self.infer(env),
        }
    }
}
