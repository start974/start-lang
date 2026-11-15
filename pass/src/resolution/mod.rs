//! `sir` → `kir`, for every file of a project (files, TUI inputs): each file
//! makes a module. First the dependency graph of the file on its `sir`
//! (`Graph`): a vertex per definition, the target of each use of a name, in
//! the scope of the mode (`Mode`); then the `kir` built from it, its
//! definitions declared in topological order.

mod env;
mod error;
mod graph;
pub use env::Env;
pub use graph::{Def, Graph, Mode, Target, Vertex};
