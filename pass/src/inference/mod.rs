//! `kir` → `kir`: every expression definition without a written type gets
//! the type of its body, in the order of the dependency graph (a definition
//! after the ones it uses); a type it cannot find (a body with an error)
//! stays empty, the type checking gives the error. Each node infers its content,
//! in an `Env` it leaves unchanged: a module declares its definitions in a
//! sub env; the caller keeps their types for the next modules (`Env::keep`).

mod env;
mod inferring;
pub use env::Env;

/// `kir` → `kir`, on each node: `kir.infer(&env)`; `env` is unchanged,
/// keeping the types of the module for the next ones is up to the caller
/// (`Env::keep`)
pub trait Inferring {
    /// what the node gives: the module typed, the type of a definition or of
    /// an expression
    type Output;

    /// infer `self` in `env`
    fn infer(self, env: &Env) -> Self::Output;
}
