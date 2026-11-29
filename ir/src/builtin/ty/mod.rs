mod integer;
mod signed;
mod unsigned;

pub use integer::Integer;
pub use signed::Signed;
pub use unsigned::Unsigned;

/// type known by the compiler, a keyword: `i8` … `isize`, `u8` … `usize`,
/// `bool`, `char`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    /// signed integers
    Signed(Signed),
    /// unsigned integers
    Unsigned(Unsigned),
    /// booleans
    Bool,
    /// characters
    Char,
}

impl Type {
    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            Type::Signed(signed) => signed.source_name(),
            Type::Unsigned(unsigned) => unsigned.source_name(),
            Type::Bool => "bool",
            Type::Char => "char",
        }
    }
}

impl From<Signed> for Type {
    fn from(signed: Signed) -> Type {
        Type::Signed(signed)
    }
}

impl From<Unsigned> for Type {
    fn from(unsigned: Unsigned) -> Type {
        Type::Unsigned(unsigned)
    }
}
