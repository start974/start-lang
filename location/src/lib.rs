//! Where the code comes from: a source (`SourceId`), its kind (`FileKind`),
//! and a place in it (`Span`), shared by the IRs and the errors.

mod file_kind;
mod source_id;
mod span;

pub use file_kind::FileKind;
pub use source_id::SourceId;
pub use span::Span;
pub use span::Spanned;
pub use span::SpannedSet;
