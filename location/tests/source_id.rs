//! `SourceId`

use location::SourceId;
use std::path::PathBuf;

#[test]
fn source_id_display() {
    let id_unknown = SourceId::Unknown;
    let id_tui = SourceId::Tui(3);
    let id_file = SourceId::File(PathBuf::from("test.snbx"));
    let id_url = SourceId::Url("test".to_string());

    assert_eq!(id_unknown.to_string(), "unknown");
    assert_eq!(id_tui.to_string(), "input_3");
    assert_eq!(id_file.to_string(), "test.snbx");
    assert_eq!(id_url.to_string(), "test");
}

#[test]
fn name_of_each_source() {
    let cases = [
        (SourceId::File("dir/b.scod".into()), "b"),
        (SourceId::Url("input 3".into()), "input_3"),
        // a document of the LSP: its stem, not the whole URL
        (
            SourceId::Url("file:///home/me/project/main.snbx".into()),
            "main",
        ),
        (SourceId::Tui(2), "input_2"),
        (SourceId::Unknown, "unknown"),
        // a path without a file name
        (SourceId::File(PathBuf::from("..")), "unknown"),
        (SourceId::File(PathBuf::from("/")), "unknown"),
    ];
    for (source, name) in cases {
        assert_eq!(source.name(), name, "{source:?}");
    }
}
