use std::path::PathBuf;

// ==========================================================================
// SourceId
// ==========================================================================

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SourceId {
    /// no source: an error of the tool, not of a code (`The TUI needs a
    /// terminal.`)
    Unknown,
    /// the input `n` of the TUI
    Tui(usize),
    File(PathBuf),
    Url(String),
}

impl std::fmt::Display for SourceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            SourceId::Unknown => write!(f, "unknown"),
            SourceId::Tui(n) => write!(f, "input_{n}"),
            SourceId::File(path) => write!(f, "{}", path.display()),
            SourceId::Url(url) => write!(f, "{url}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
