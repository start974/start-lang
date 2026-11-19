//! `sir` → `kir`, for every file of a project (files, TUI inputs): each file
//! makes a module. First the dependency graph of the file on its `sir`
//! (`Graph`): a vertex per definition, the target of each use of a name, in
//! the scope of the kind of the file (`FileKind`); then its order, each definition after the
//! ones it uses; then the `kir` built from both, its definitions declared in
//! that order: the order of their ids.

mod building;
mod env;
mod error;
mod graph;
pub use env::Env;
pub use error::Error;
pub use graph::{Def, Graph, Target, Vertex};

use diagnostic::Partial;
use ir::{kir, sir};

/// `sir` → `kir`: `file.resolve(&env)`; `env` is unchanged, keeping the
/// module for the next files is up to the caller (`Env::keep`)
pub trait Resolving {
    /// the module of `self`, the next one of `env`, its names in the scope
    /// of its kind; even with errors, every error
    fn resolve(&self, env: &Env) -> Partial<kir::Module, Error>;
}

impl Resolving for sir::File {
    fn resolve(&self, env: &Env) -> Partial<kir::Module, Error> {
        Graph::new(self, env).and_then(|graph| {
            (graph.order()).map(|order| building::module(self, &graph, order, env))
        })
    }
}
