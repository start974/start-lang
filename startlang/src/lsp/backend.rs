//! The language server: the documents it holds, and the requests it answers.

use super::diagnostics::diagnostics;
use super::document::Document;
use std::collections::HashMap;
use std::sync::Mutex;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer};

// ============================================================================
// Backend
// ============================================================================

/// the language server: its client, and the hovers of each open document
#[derive(Debug)]
pub struct Backend {
    client: Client,
    /// the hovers of each document, from its last change
    documents: Mutex<HashMap<Url, Document>>,
}

impl From<Client> for Backend {
    fn from(client: Client) -> Self {
        Self {
            client,
            documents: Mutex::default(),
        }
    }
}
// ============================================================================
// Identity
// ============================================================================

impl Backend {
    /// get language server name
    pub fn name() -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    /// version of language
    pub fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }
}

// ============================================================================
// Changes
// ============================================================================

impl Backend {
    /// on_change is called when the document is opened or changed
    async fn on_change(&self, params: TextDocumentItem) {
        self.client
            .log_message(MessageType::INFO, "LSP on change")
            .await;

        let uri = params.uri.clone();
        let (diags, document) = tokio::task::spawn_blocking(move || diagnostics(&uri, params.text))
            .await
            .expect("the interpreter task panicked");
        (self.documents.lock())
            .expect("no task panics holding the documents")
            .insert(params.uri.clone(), document);

        self.client
            .publish_diagnostics(params.uri, diags, Some(params.version))
            .await;
    }
}

// ============================================================================
// Language server
// ============================================================================

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(
        &self,
        _: InitializeParams,
    ) -> tower_lsp::jsonrpc::Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: Self::name().to_string(),
                version: Some(Self::version().to_string()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "LSP initialized")
            .await;
    }

    async fn shutdown(&self) -> tower_lsp::jsonrpc::Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        self.on_change(params.text_document).await;
    }

    async fn hover(&self, params: HoverParams) -> tower_lsp::jsonrpc::Result<Option<Hover>> {
        let at = params.text_document_position_params;
        let documents = (self.documents.lock()).expect("no task panics holding the documents");
        Ok((documents.get(&at.text_document.uri)).and_then(|doc| doc.hover(at.position)))
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        for change in params.content_changes {
            self.client
                .log_message(MessageType::INFO, &format!("LSP change: {}", change.text))
                .await;
            self.on_change(TextDocumentItem {
                uri: params.text_document.uri.clone(),
                language_id: Self::name().to_string(),
                version: params.text_document.version,
                text: change.text,
            })
            .await;
        }
    }
}
