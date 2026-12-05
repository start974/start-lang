//! The floating-point types: `f32` and `f64`.

// ============================================================================
// Float
// ============================================================================

/// a floating-point type: the type a decimal number can be written in
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Float {
    F32,
    F64,
}

impl Float {
    /// every floating-point type
    pub const ALL: [Float; 2] = [Float::F32, Float::F64];

    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            Float::F32 => "f32",
            Float::F64 => "f64",
        }
    }
}
