//! `common`: the errors every tool can give, each at no place of a source

use diagnostic::Diagnostic;
use ir::location::FileKind;
use ir::location::{Span, Spanned};
use pass::common::{self, Error, ReadFile, UnknownExtension, WriteFile};
use std::path::Path;

/// the error of a kind, as a tool holds it
fn errors() -> [Error; 3] {
    let path = Path::new("a.snbx");
    [
        ReadFile::new(path).into(),
        UnknownExtension::new(path).into(),
        WriteFile::new(path).into(),
    ]
}

#[test]
fn each_kind_has_its_code() {
    let codes: Vec<_> = errors().iter().map(Diagnostic::code).collect();
    assert_eq!(codes, [2, 3, 4]);
    let names: Vec<_> = errors().iter().map(Diagnostic::name).collect();
    assert_eq!(names, ["COM-002", "COM-003", "COM-004"]);
}

#[test]
fn the_title_quotes_the_path() {
    let titles: Vec<_> = errors()
        .iter()
        .map(|e| format!("{:?}", e.title()))
        .collect();
    assert!(titles.iter().all(|title| title.contains("a.snbx")));
}

#[test]
fn no_place_in_a_source_and_no_text() {
    for error in errors() {
        assert_eq!(error.span(), Span::default());
        assert_eq!(
            format!("{:?}", error.text()),
            format!("{:?}", diagnostic::Message::nil())
        );
        assert_ne!(
            format!("{:?}", error.help()),
            format!("{:?}", diagnostic::Message::nil())
        );
    }
}

/// a directory of its own for the files of a test
fn dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("startlang-common-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_kind_from_the_extension() {
    assert_eq!(
        common::kind_of(Path::new("a.scod")).unwrap(),
        FileKind::Code
    );
    assert_eq!(
        common::kind_of(Path::new("a.snbx")).unwrap(),
        FileKind::Sandbox
    );
    let err = common::kind_of(Path::new("a.st")).unwrap_err();
    assert_eq!(Error::from(err).code(), 3);
}

#[test]
fn a_file_read_with_its_kind() {
    let path = dir("read").join("a.snbx");
    std::fs::write(&path, "#eval 1.").unwrap();
    assert_eq!(
        common::read(&path).unwrap(),
        (FileKind::Sandbox, "#eval 1.".to_string())
    );
}

#[test]
fn a_file_not_read_without_a_kind_nor_when_missing() {
    let dir = dir("unread");
    let unknown = common::read(&dir.join("a.txt")).unwrap_err();
    assert_eq!(unknown.code(), 3);
    let missing = common::read(&dir.join("missing.snbx")).unwrap_err();
    assert_eq!(missing.code(), 2);
}

#[test]
fn a_file_written_or_not() {
    let dir = dir("write");
    let path = dir.join("a.snbx");
    common::write(&path, "#eval 2.").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "#eval 2.");
    let err = common::write(&dir.join("none").join("a.snbx"), "").unwrap_err();
    assert_eq!(Error::from(err).code(), 4);
}
