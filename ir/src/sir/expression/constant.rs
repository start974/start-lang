use crate::builtin::Unsigned;
use num_bigint::BigUint;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its span the one of its expression
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `true` / `false`
    Bool(bool),
    /// the value of the number, and the type written after its digits, its
    /// suffix (`42u8`)
    Number(BigUint, Option<Unsigned>),
    Character(char),
}
