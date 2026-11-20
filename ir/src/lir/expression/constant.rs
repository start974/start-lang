/// natural number, as large as the largest integer
// shortcut: until the sized integers of the vm (step 5)
pub type Nat = u128;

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
