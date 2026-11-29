use num_bigint::BigInt;

/// a signed integer type, a keyword: `i8` … `isize`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Signed {
    /// signed integer of 8 bits
    I8,
    /// signed integer of 16 bits
    I16,
    /// signed integer of 32 bits
    I32,
    /// signed integer of 64 bits
    I64,
    /// signed integer of 128 bits
    I128,
    /// signed integer of the size of a pointer
    Isize,
}

impl Signed {
    /// every signed integer type
    pub const ALL: [Signed; 6] = [
        Signed::I8,
        Signed::I16,
        Signed::I32,
        Signed::I64,
        Signed::I128,
        Signed::Isize,
    ];

    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            Signed::I8 => "i8",
            Signed::I16 => "i16",
            Signed::I32 => "i32",
            Signed::I64 => "i64",
            Signed::I128 => "i128",
            Signed::Isize => "isize",
        }
    }

    /// the number of bytes of the type (for `isize`, the one of the host)
    pub fn size(self) -> usize {
        match self {
            Signed::I8 => size_of::<i8>(),
            Signed::I16 => size_of::<i16>(),
            Signed::I32 => size_of::<i32>(),
            Signed::I64 => size_of::<i64>(),
            Signed::I128 => size_of::<i128>(),
            Signed::Isize => size_of::<isize>(),
        }
    }

    /// the smallest of `i8` … `i128` that holds `value` (never `isize`); none
    /// if it is out of `i128`
    pub fn smallest(value: &BigInt) -> Option<Signed> {
        [
            Signed::I8,
            Signed::I16,
            Signed::I32,
            Signed::I64,
            Signed::I128,
        ]
        .into_iter()
        .find(|ty| ty.holds(value))
    }

    /// the smallest value of the type (for `isize`, the one of the host)
    pub fn min(self) -> i128 {
        match self {
            Signed::I8 => i8::MIN.into(),
            Signed::I16 => i16::MIN.into(),
            Signed::I32 => i32::MIN.into(),
            Signed::I64 => i64::MIN.into(),
            Signed::I128 => i128::MIN,
            Signed::Isize => isize::MIN as i128,
        }
    }

    /// the largest value of the type (for `isize`, the one of the host)
    pub fn max(self) -> i128 {
        match self {
            Signed::I8 => i8::MAX.into(),
            Signed::I16 => i16::MAX.into(),
            Signed::I32 => i32::MAX.into(),
            Signed::I64 => i64::MAX.into(),
            Signed::I128 => i128::MAX,
            Signed::Isize => isize::MAX as i128,
        }
    }

    /// whether `value` is between the smallest and the largest of the type
    pub fn holds(self, value: &BigInt) -> bool {
        *value >= BigInt::from(self.min()) && *value <= BigInt::from(self.max())
    }
}
