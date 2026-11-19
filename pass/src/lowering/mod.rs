//! `pir` → `sir`: the artefacts of `pir` dropped, nothing resolved.
//!
//! - one node per construct: keyword variants merged, parentheses dropped
//!   (the span of the expression keeps them), comments and trivia dropped;
//! - the documentation read as markdown (`markdown`): of a definition, the
//!   `(** … *)` written just before its keyword; of the module, the first `(** … *)` of the file
//!   followed by a blank line;
//! - a use is its name and its span (`resolution` resolves it).
//!
//! A file of code holds definitions only: a command there is an error (401),
//! left out.

mod error;
mod lowerer;
mod markdown;

pub use error::Error;

use diagnostic::Partial;
use ir::token::DocComment;
use ir::{pir, sir};

/// `pir` → `sir`: `pir.lower()`, `doc.lower()`
pub trait Lowering {
    /// the node of `sir` lowered
    type Output;

    /// `self` lowered
    fn lower(&self) -> Self::Output;
}

/// every command of the file: the definitions of a file of code, every
/// command of a sandbox; a command in a file of code left out, with its error
impl Lowering for pir::File {
    type Output = Partial<sir::File, Error>;

    fn lower(&self) -> Self::Output {
        lowerer::file(self)
    }
}

/// the markdown of a documentation: read from its text, or already read
impl Lowering for DocComment {
    type Output = sir::Documentation;

    fn lower(&self) -> Self::Output {
        match self {
            DocComment::Raw(text) => markdown::documentation(text),
            DocComment::Markdown(md) => md.clone(),
        }
    }
}
