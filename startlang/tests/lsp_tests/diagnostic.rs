use tower_lsp::lsp_types::*;

use super::TestContext;

/// the lexer and the parser go on after an error: the lexing error of
/// `main.snbx` first, then its parsing errors; they stop the passes, its
/// resolution errors are not reported
fn test_error(diag: PublishDiagnosticsParams, uri: &Url) {
    assert_eq!(&diag.uri, uri);

    let mut ds = diag.diagnostics.into_iter();
    let d = ds.next().unwrap();
    assert_eq!(d.severity, Some(DiagnosticSeverity::ERROR));
    assert_eq!(d.range.start.line, 7);
    assert_eq!(d.range.start.character, 14);
    assert_eq!(d.range.end.line, 8);
    assert_eq!(d.range.end.character, 0);
    assert_eq!(d.message, "unexpected character.");
    // the blocks, then the help
    let related: Vec<_> = d
        .related_information
        .unwrap()
        .into_iter()
        .map(|info| info.message)
        .collect();
    assert_eq!(
        related[..3],
        [
            "Expected: \"'\"",
            "Found: <LF> (new line)",
            "Recovery: the character is skipped"
        ]
    );

    let codes: Vec<_> = ds.map(|d| d.code).collect();
    assert!(!codes.is_empty(), "parsing errors after the lexing one");
    assert!(
        codes
            .iter()
            .all(|code| code == &Some(NumberOrString::String("PAR-002".to_string()))),
        "only parsing errors after the lexing one: {codes:?}"
    );
}

#[tokio::test]
async fn did_open() {
    let mut ctx = TestContext::new("diagnostic");
    ctx.initialize().await;
    let text_document =
        ctx.document_item("main.snbx", include_str!("workspace/diagnostic/main.snbx"));
    ctx.notify::<notification::DidOpenTextDocument>(DidOpenTextDocumentParams { text_document })
        .await;
    let uri = ctx.doc_uri("main.snbx");

    let dp = ctx.recv::<PublishDiagnosticsParams>().await;
    test_error(dp, &uri);
}

#[tokio::test]
async fn did_change() {
    let mut ctx = TestContext::new("diagnostic");
    ctx.initialize().await;
    let text_document = ctx.versioned_document("main.snbx");
    let change = TextDocumentContentChangeEvent {
        range: None,
        range_length: None,
        text: include_str!("workspace/diagnostic/main.snbx").to_string(),
    };

    ctx.notify::<notification::DidChangeTextDocument>(DidChangeTextDocumentParams {
        text_document,
        content_changes: vec![change.clone(), change],
    })
    .await;
    let uri = ctx.doc_uri("main.snbx");

    let dp = ctx.recv::<PublishDiagnosticsParams>().await;
    test_error(dp, &uri);
    let dp = ctx.recv::<PublishDiagnosticsParams>().await;
    test_error(dp, &uri);
}

#[tokio::test]
async fn did_open_print() {
    let mut ctx = TestContext::new("diagnostic");
    ctx.initialize().await;
    let text_document =
        ctx.document_item("info.snbx", include_str!("workspace/diagnostic/info.snbx"));
    ctx.notify::<notification::DidOpenTextDocument>(DidOpenTextDocumentParams { text_document })
        .await;

    let uri = ctx.doc_uri("info.snbx");
    let diag = ctx.recv::<PublishDiagnosticsParams>().await;

    assert_eq!(diag.uri, uri);

    // the value of `Eval a.`, `Help a.` and `TypeOf a.`
    assert_eq!(diag.diagnostics.len(), 3);
    for d in diag.diagnostics {
        assert_eq!(d.severity, Some(DiagnosticSeverity::INFORMATION));
    }
}
