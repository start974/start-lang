use startlang::lsp::diagnostics::diagnostics;
use tower_lsp::lsp_types::{HoverContents, MarkedString, Position, Url};

/// the hover at `line`, `character` of `text`
fn hover(text: &str, line: u32, character: u32) -> Option<String> {
    let url = Url::parse("file:///m.snbx").unwrap();
    let (_, document) = diagnostics(&url, text.to_string());
    let hover = document.hover(Position { line, character })?;
    match hover.contents {
        HoverContents::Scalar(MarkedString::LanguageString(code)) => Some(code.value),
        other @ (HoverContents::Scalar(_) | HoverContents::Array(_) | HoverContents::Markup(_)) => {
            panic!("a code: {other:?}")
        }
    }
}

const SOURCE: &str = "type N := u8\n(** the answer *)\ndef a : N := 42\n#eval a\n#help N";

#[test]
fn the_help_of_each_name() {
    // the definition, a use, a type as written, a `#help`
    assert_eq!(hover(SOURCE, 2, 4).as_deref(), Some("a : N\n  the answer"));
    assert_eq!(hover(SOURCE, 3, 6).as_deref(), Some("a : N\n  the answer"));
    assert_eq!(hover(SOURCE, 2, 8).as_deref(), Some("N := u8"));
    assert_eq!(hover(SOURCE, 4, 6).as_deref(), Some("N := u8"));
    // no name there
    assert_eq!(hover(SOURCE, 2, 14), None);
}

#[test]
fn from_the_kir_when_the_checking_fails() {
    // `b : char := a`: a type error, the types still inferred
    let text = "def a := 1\ndef b : char := a";
    assert_eq!(hover(text, 1, 16).as_deref(), Some("a : i32"));
    assert_eq!(hover(text, 1, 4).as_deref(), Some("b : char"));
}

#[test]
fn from_the_kir_with_an_error_of_the_resolution() {
    let text = "def a := 1\n#eval a\n#eval nope";
    assert_eq!(hover(text, 1, 6).as_deref(), Some("a : i32"));
}
