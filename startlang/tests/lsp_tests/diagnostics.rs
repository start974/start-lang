use startlang::lsp::diagnostics::diagnostics;
use tower_lsp::lsp_types::{NumberOrString, Url};

/// the codes of the diagnostics of `content`, a document at `url`
fn codes(url: &str, content: &str) -> Vec<Option<NumberOrString>> {
    let url = Url::parse(url).unwrap();
    let (diagnostics, _) = diagnostics(&url, content.to_string());
    diagnostics.into_iter().map(|d| d.code).collect()
}

#[test]
fn a_document_of_code_resolved_as_code() {
    let code = |name: &str| Some(NumberOrString::String(name.to_string()));
    let scod = "file:///m.scod";
    assert_eq!(codes(scod, "def a := 1\n#eval a"), [code("PAR-002")]);
    assert_eq!(codes(scod, "def a := 1\ndef a := 2"), [code("RES-004")]);
    // a sandbox has commands, and shadows
    let snbx = "file:///m.snbx";
    let commands = codes(snbx, "def a := 1\n#eval a");
    assert!(!commands.contains(&code("PAR-002")), "{commands:?}");
    assert!(codes(snbx, "def a := 1\ndef a := 2").is_empty());
}

#[test]
fn a_document_without_a_kind_only_its_extension_in_error() {
    let url = Url::parse("file:///dir/m.st").unwrap();
    let (diagnostics, _) = diagnostics(&url, "#eval x".to_string());
    let codes: Vec<_> = diagnostics.iter().map(|d| d.code.clone()).collect();
    assert_eq!(codes, [Some(NumberOrString::String("COM-003".to_string()))]);
    assert!(
        diagnostics[0].message.contains("/dir/m.st"),
        "{}",
        diagnostics[0].message
    );
}
