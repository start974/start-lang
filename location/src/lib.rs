//! Where the code comes from: a source (`SourceId`), its kind (`FileKind`),
//! and a place in it (`Span`), shared by the IRs and the errors.

// the paths the derive writes (`::location::…`) also inside this crate
extern crate self as location;

mod file_kind;
mod source_id;
mod span;
mod spanned;

pub use file_kind::FileKind;
/// `#[derive(Spanned)]`: an enum whose variants each hold one `Spanned`
/// gives the span of the variant at hand
pub use location_derive::Spanned;
pub use source_id::SourceId;
pub use span::Span;
pub use spanned::{Spanned, SpannedSet};
