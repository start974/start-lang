//! Diagnostics of the resolution errors: names that resolve to no definition,
//! or to a definition of the other kind (types and expressions share one
//! namespace); one module per kind, each a `Diagnostic`.

mod cycle;
mod defined_twice;
mod not_found;
mod wrong_kind;

pub use cycle::Cycle;
pub use defined_twice::DefinedTwice;
pub use not_found::{Expected, NotFound};
pub use wrong_kind::WrongKind;

use diagnostic::Diagnostic;
use location::Spanned;

// ============================================================================
// Tag
// ============================================================================

/// the tag of the errors of this pass
const TAG: &str = "RES";

// what is done with an error (`recovery`)
// ============================================================================
// Recovery
// ============================================================================

/// a name that resolves to nothing
pub(super) const REPLACED: &str = "the name is replaced by an error, not checked further";
/// a `help` of no definition
pub(super) const LEFT_OUT_COMMAND: &str = "the command is left out";

// ============================================================================
// Error
// ============================================================================

/// an error of the resolution: each kind a `Diagnostic` of its own, the
/// variant at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// no definition of the name is visible (501)
    NotFound(NotFound),
    /// a name of the other kind (503)
    WrongKind(WrongKind),
    /// a name defined twice in a file of code (504)
    DefinedTwice(DefinedTwice),
    /// definitions that use each other (505)
    Cycle(Cycle),
}

// ============================================================================
// Conversions
// ============================================================================

impl From<NotFound> for Error {
    fn from(err: NotFound) -> Self {
        Error::NotFound(err)
    }
}

impl From<WrongKind> for Error {
    fn from(err: WrongKind) -> Self {
        Error::WrongKind(err)
    }
}

impl From<DefinedTwice> for Error {
    fn from(err: DefinedTwice) -> Self {
        Error::DefinedTwice(err)
    }
}

impl From<Cycle> for Error {
    fn from(err: Cycle) -> Self {
        Error::Cycle(err)
    }
}
