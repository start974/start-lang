//! `startlang lsp`: the language server, over stdin and stdout.

use tower_lsp::{LspService, Server};

pub mod backend;
pub mod diagnostics;
pub mod document;
mod error;
pub mod position_memo;

pub use error::Error;

// ============================================================================
// Run
// ============================================================================

/// serve the language server on stdin and stdout
pub async fn run() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    let (service, socket) = LspService::new(backend::Backend::from);
    Server::new(stdin, stdout, socket).serve(service).await;
}
