//! `FileKind`

use location::{FileKind, SourceId};

#[test]
fn kind_from_the_extension() {
    let file = |path: &str| FileKind::of(&SourceId::File(path.into()));
    assert_eq!(file("dir/a.scod"), Some(FileKind::Code));
    assert_eq!(file("a.snbx"), Some(FileKind::Sandbox));
    assert_eq!(file("a.st"), None);
    assert_eq!(file("a"), None);
    let url = SourceId::Url("file:///dir/a.scod".to_string());
    assert_eq!(FileKind::of(&url), Some(FileKind::Code));
    assert_eq!(FileKind::of(&SourceId::Tui(1)), Some(FileKind::Sandbox));
    assert_eq!(FileKind::of(&SourceId::Unknown), None);
}
