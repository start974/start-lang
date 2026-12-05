//! The `startlang` tool: its commands (`run`, `format`, `tui`, `lsp`), as a
//! library for the binary and for the integration tests; `printer` is what
//! they print with.

pub mod format;
pub mod lsp;
pub mod printer;
pub mod run;
pub mod tui;
