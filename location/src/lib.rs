//! Where the code comes from: a source (`SourceId`), and a place in it
//! (`Span`), shared by the IRs and the errors.

mod source_id;
mod span;

pub use source_id::SourceId;
pub use span::Span;
pub use span::Spanned;
pub use span::SpannedSet;
