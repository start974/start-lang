//! `kir` → `kir`: every expression definition without a written type gets
//! the type of its body, in the order of the dependency graph (a definition
//! after the ones it uses); a type it cannot find stays empty: a body with an
//! error already reported, or a number above the largest type, the error of
//! the inference. Each node infers its content, in an `Env` it leaves
//! unchanged: a module declares its definitions in a sub env; the caller keeps
//! their types for the next modules (`Env::keep`).

use diagnostic::Partial;

mod env;
mod error;
mod expression;
mod literal;
mod module;

pub use env::Env;
pub use error::Error;

// ============================================================================
// Infer
// ============================================================================

/// the types of a node, found both ways: forward, from the node itself
/// (`infer`), and backward, from where it is written (`infer_as`). `env` is
/// unchanged, keeping the types of a module for the next ones is up to the
/// caller (`Env::keep`)
pub trait Infer: Sized {
    /// the type the node is written for
    type Ty;

    /// `self` with the types it gives itself, and every error found (a
    /// `Partial` already holds a `Vec` of them)
    fn infer(self, env: &Env) -> Partial<Self, Error>;

    /// `self` with the type `expected` it is written for
    fn infer_as(self, expected: Self::Ty, env: &Env) -> Partial<Self, Error>;
}
