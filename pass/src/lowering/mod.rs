//! `pir` → `sir`: the artefacts of `pir` dropped, nothing resolved.
//!
//! - one node per construct: keyword variants merged, parentheses dropped
//!   (the span of the expression keeps them), comments and trivia dropped;
//! - the documentation read as markdown (`ir::documentation`): of a
//!   definition, the `(** … *)` written just before its keyword; of the
//!   module, the first `(** … *)` of the file followed by a blank line;
//! - a use is its name and its span (`resolution` resolves it).
//!
//! - a number that does not fit the type of its suffix is an error (002), read
//!   as the closest value of the type.
//!
//! A file of code has its definitions and its `main` (`sir::file::Code`), a
//! sandbox its commands (`sir::file::Sandbox`): the parsing has told them
//! apart.

mod definition;
mod error;
mod expression;
mod file;
mod query;
mod ty;

pub use error::{DecimalOutOfRange, Error, OutOfRange};

use diagnostic::Partial;
use ir::sir;
use ir::token::DocComment;

// ===========================================================================
// Lowering
// ===========================================================================

/// `pir` → `sir`: `pir.lower()`, `doc.lower()`
pub trait Lowering {
    /// the node of `sir` lowered
    type Output;

    /// `self` lowered, with every error found
    fn lower(&self) -> Partial<Self::Output, Error>;
}

// ===========================================================================
// Documentation
// ===========================================================================

/// the markdown of a documentation: read from its text, or already read
impl Lowering for DocComment {
    type Output = sir::Documentation;

    fn lower(&self) -> Partial<Self::Output, Error> {
        Partial::ok(match self {
            DocComment::Raw(text) => sir::Documentation::read(text),
            DocComment::Markdown(md) => md.clone(),
        })
    }
}
