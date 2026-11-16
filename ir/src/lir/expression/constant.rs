use num_bigint::BigUint;

/// natural number, unbounded
pub type Nat = BigUint;

// ============================================================================
// Constant
// ============================================================================

/// constant value, its type erased
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    Nat(Nat),
    Bool(bool),
    Char(char),
}
