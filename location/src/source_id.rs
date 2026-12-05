//! Where the code comes from: a file, or no source.

use std::path::{Path, PathBuf};

// ============================================================================
// SourceId
// ============================================================================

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

impl SourceId {
    /// its name: a file or a URL (LSP) named after its stem
    /// (`file:///dir/main.snbx` is `main`), an input of the TUI after its
    /// number (`input_3`); `unknown` without a name (`..`)
    pub fn name(&self) -> String {
        /// the name of `path` without its extension; `unknown` without one
        fn stem(path: &Path) -> String {
            path.file_stem().map_or_else(
                || "unknown".to_string(),
                |stem| stem.to_string_lossy().into_owned(),
            )
        }
        match self {
            SourceId::File(path) => stem(path),
            SourceId::Url(url) => stem(Path::new(url)).replace(' ', "_"),
            SourceId::Tui(n) => format!("input_{n}"),
            SourceId::Unknown => "unknown".to_string(),
        }
    }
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
