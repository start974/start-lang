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
