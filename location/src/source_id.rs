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
