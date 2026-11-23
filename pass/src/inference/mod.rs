//! `kir` → `kir`: every expression definition without a written type gets
//! the type of its body, in the order of the dependency graph (a definition
//! after the ones it uses); a type it cannot find stays empty: a body with an
//! error already reported, or a number above the largest type, the error of the
//! inference. Each node infers its content,
//! in an `Env` it leaves unchanged: a module declares its definitions in a
//! sub env; the caller keeps their types for the next modules (`Env::keep`).

use diagnostic::Partial;

mod env;
mod error;
mod inferring;
pub use env::Env;
pub use error::Error;
pub use inferring::constant_type;

/// `kir` → `kir`, on each node: `kir.infer(&env)`; `env` is unchanged,
/// keeping the types of the module for the next ones is up to the caller
/// (`Env::keep`)
pub trait Inferring: Sized {
    /// infer `self` in `env`: itself inferred, and every error found (a
    /// `Partial` already holds a `Vec` of them)
    fn infer(self, env: &Env) -> Partial<Self, Error>;
}
