//! `pir` → `sir`: the artefacts of `pir` dropped, nothing resolved.
//!
//! - one node per construct: keyword variants merged, parentheses dropped
//!   (the span of the expression keeps them), comments and trivia dropped;
//! - the documentation read as markdown (`markdown`): of a definition, the
//!   `(** … *)` written just before its keyword; of the module, the first `(** … *)` of the file
//!   followed by a blank line;
//! - a use is its name and its span (`resolution` resolves it).
//!
//! - a unary minus on a number is the negative number (`-5`, `-128i8`); on
//!   anything else it is an error (003), the minus left out (work in progress);
//! - a number that does not fit the type of its suffix is an error (004), read
//!   as the closest value of the type.
//!
//! A file of code holds definitions only: a command there is an error (002),
//! left out.

mod error;
mod lowerer;
mod markdown;

pub use error::{CommandOutsideASandbox, Error, OutOfRange, WorkInProgress};

use diagnostic::Partial;
use ir::sir;
use ir::token::DocComment;

/// `pir` → `sir`: `pir.lower()`, `doc.lower()`
pub trait Lowering {
    /// the node of `sir` lowered
    type Output;

    /// `self` lowered, with every error found
    fn lower(&self) -> Partial<Self::Output, Error>;
}

/// the markdown of a documentation: read from its text, or already read
impl Lowering for DocComment {
    type Output = sir::Documentation;

    fn lower(&self) -> Partial<Self::Output, Error> {
        Partial::ok(read(self))
    }
}

/// the markdown of `doc`
fn read(doc: &DocComment) -> sir::Documentation {
    match doc {
        DocComment::Raw(text) => markdown::documentation(text),
        DocComment::Markdown(md) => md.clone(),
    }
}
