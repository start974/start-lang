//! `startlang format`: the formatted text of a file, written back, printed, or
//! compared with the file.

use std::path::Path;

mod diff;
mod error;
mod formatter;

pub use error::Error;

// ============================================================================
// Mode
// ============================================================================

/// what `startlang format` does with the formatted text
#[derive(Debug, Clone, Copy)]
pub enum Mode {
    /// write it back to the file
    Overwrite,
    /// print the differences with the file, fail if there are some
    Diff,
    /// print it
    Print,
}

// ============================================================================
// Run
// ============================================================================

/// run formatter on file
pub fn run(path: &Path, mode: Mode) -> i32 {
    let mut formatter = formatter::Formatter::new(path);
    formatter.run(mode);
    formatter.err_code
}
