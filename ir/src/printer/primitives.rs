//! `Pretty` of the primitive types: their digits as the builder wants them,
//! without annotation (the IR that prints them annotates what it gets).

use super::{DocBuilder, Pretty, shortest};
use bigdecimal::BigDecimal;
use num_bigint::{BigInt, BigUint};
use pretty::RcDoc;

// ============================================================================
// Booleans and characters
// ============================================================================

/// `true` or `false`
impl<Builder, Aux> Pretty<Builder, Aux> for bool
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        Builder::text(self.to_string())
    }
}

/// between quotes, escaped
impl<Builder, Aux> Pretty<Builder, Aux> for char
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        Builder::character(*self)
    }
}

// ============================================================================
// Integers
// ============================================================================

impl<Builder, Aux> Pretty<Builder, Aux> for i8
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for i16
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for i32
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for i64
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for i128
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for isize
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for u8
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for u16
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for u32
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for u64
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for u128
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for usize
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(*self))
    }
}

// ============================================================================
// Floating-point numbers
// ============================================================================

/// its shortest digits
impl<Builder, Aux> Pretty<Builder, Aux> for f32
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.decimal(&shortest(self))
    }
}

/// its shortest digits
impl<Builder, Aux> Pretty<Builder, Aux> for f64
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.decimal(&shortest(self))
    }
}

// ============================================================================
// Numbers of any size
// ============================================================================

/// an integer of any size
impl<Builder, Aux> Pretty<Builder, Aux> for BigInt
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(self)
    }
}

/// an unsigned integer of any size
impl<Builder, Aux> Pretty<Builder, Aux> for BigUint
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.integer(&BigInt::from(self.clone()))
    }
}

/// a decimal number of any size
impl<Builder, Aux> Pretty<Builder, Aux> for BigDecimal
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        b.decimal(self)
    }
}
