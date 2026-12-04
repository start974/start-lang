use tower_lsp::{LspService, Server};

pub mod backend;
pub mod diagnostics;
pub mod document;
mod error;
pub mod position_memo;

pub use error::Error;

pub async fn run() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    let (service, socket) = LspService::new(backend::Backend::from);
    Server::new(stdin, stdout, socket).serve(service).await;
}
