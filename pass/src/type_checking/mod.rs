//! `kir` → `tir`: the types of `kir` (written or inferred) checked, every
//! expression gets its type; the module keeps the layout of `kir` (its
//! definitions by id, its commands). Each node checks its content in an
//! `Env` it leaves unchanged: a module declares its definitions in a sub
//! env; the caller keeps the module for the next ones (`Env::keep`).

mod checking;
mod env;
mod error;

pub use env::Env;
pub use error::Error;

type Result<T, E = Vec<Error>> = std::result::Result<T, E>;

// ============================================================================
// Type checking
// ============================================================================

/// `kir` → `tir`, on each node: `kir.type_check(&env)`; `env` is unchanged,
/// keeping the module for the next ones is up to the caller (`Env::keep`)
pub trait TypeChecking {
    /// what the node gives: the module checked, a definition, an
    /// expression, a type as given
    type Output;

    /// check `self` in `env`
    fn type_check(self, env: &Env) -> Result<Self::Output, Vec<Error>>;
}
