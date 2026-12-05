//! `startlang run <file>`: every pass on the file.

mod compiler;
mod error;
mod phases;

pub use compiler::Compiler;
pub use error::{Error, MissingMain};

use std::path::Path;

// ============================================================================
// Debug
// ============================================================================

/// a phase whose IR `--debug` prints
#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq)]
pub enum Debug {
    Lexing,
    Parsing,
    Lowering,
    Resolution,
    Dependencies,
    Inference,
    TypeChecking,
    Codegen,
}

// ============================================================================
// Run
// ============================================================================

/// run the file at `path`, printing first the IRs of the phases in `debug`;
/// returns the exit code: the code of the only error, `1` for several, `0`
/// for none
pub fn run(path: &Path, debug: &[Debug]) -> i32 {
    Compiler::new(path, debug).run().code()
}
