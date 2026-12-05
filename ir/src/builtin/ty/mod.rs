//! The types known by the compiler: integers, floating-point numbers, booleans and characters.

use crate::printer::{AnnotateTypeBuiltin, DocBuilder, Pretty};
use pretty::RcDoc;

mod float;
mod integer;
mod signed;
mod unsigned;

pub use float::Float;
pub use integer::Integer;
pub use signed::Signed;
pub use unsigned::Unsigned;

// ============================================================================
// Type
// ============================================================================

/// type known by the compiler, a keyword: `i8` … `isize`, `u8` … `usize`,
/// `f32`, `f64`, `bool`, `char`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    /// integers, signed or not
    Integer(Integer),
    /// floating-point numbers
    Float(Float),
    /// booleans
    Bool,
    /// characters
    Char,
}

impl Type {
    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            Type::Integer(integer) => integer.source_name(),
            Type::Float(float) => float.source_name(),
            Type::Bool => "bool",
            Type::Char => "char",
        }
    }
}

impl From<Integer> for Type {
    fn from(integer: Integer) -> Type {
        Type::Integer(integer)
    }
}

impl From<Signed> for Type {
    fn from(signed: Signed) -> Type {
        Type::Integer(signed.into())
    }
}

impl From<Unsigned> for Type {
    fn from(unsigned: Unsigned) -> Type {
        Type::Integer(unsigned.into())
    }
}

impl From<Float> for Type {
    fn from(float: Float) -> Type {
        Type::Float(float)
    }
}

// ============================================================================
// Printing
// ============================================================================

/// its name as written, annotated as a builtin type
impl<Builder> Pretty<Builder> for Type
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateTypeBuiltin<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self.source_name()).annotate_type_builtin()
    }
}
