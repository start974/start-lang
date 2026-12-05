//! The base of a number: its digits, its name in the errors.

// ============================================================================
// Base
// ============================================================================

/// the base of a number: decimal, or written with a prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Base {
    Hex,
    Oct,
    Bin,
    Dec,
}

impl Base {
    /// its digits
    pub(super) fn radix(self) -> u32 {
        match self {
            Base::Hex => 16,
            Base::Oct => 8,
            Base::Bin => 2,
            Base::Dec => 10,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Base::Hex => "hexadecimal",
            Base::Oct => "octal",
            Base::Bin => "binary",
            Base::Dec => "decimal",
        }
    }

    /// its digits, for the note
    pub(super) fn digits(self) -> &'static [&'static str] {
        match self {
            Base::Hex => &["[0..9]", "[A..F]", "[a..f]"],
            Base::Oct => &["[0..7]"],
            Base::Bin => &["[0..1]"],
            Base::Dec => &["[0..9]"],
        }
    }
}
