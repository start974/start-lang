//! The files of `pir`: a module and a type for each kind of file, a file of
//! code and a sandbox, each read with its own grammar; `File` is either one.

pub mod code;
pub mod sandbox;

pub use code::FileCode;
pub use sandbox::{Command, FileSandbox};

use crate::location::{FileKind, SourceId};
use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// End Of Input
// ============================================================================

#[derive(Debug, Default)]
pub struct EndOfInput;

impl<Builder> Pretty<Builder> for EndOfInput
where
    Builder: DocBuilder,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Annotation> {
        RcDoc::nil()
    }
}

/// the end of a file after its content: the comments before it on their own
/// line, as a command, if the file has a content
fn end_pretty<'a, Builder>(
    end: &'a Option<Token<EndOfInput>>,
    has_content: bool,
    b: &Builder,
) -> RcDoc<'a, Annotation>
where
    Builder: DocBuilder,
{
    match end {
        Some(end) if end.has_comment() && has_content => Builder::line().append(end.pretty(b)),
        Some(end) => end.pretty(b),
        None => Builder::nil(),
    }
}

// ============================================================================
// File
// ============================================================================

/// a file: of code or a sandbox, by its kind
#[derive(Debug)]
pub enum File {
    Code(FileCode),
    Sandbox(FileSandbox),
}

impl File {
    /// where the file comes from
    pub fn source(&self) -> &SourceId {
        match self {
            File::Code(file) => &file.source,
            File::Sandbox(file) => &file.source,
        }
    }

    /// what it adds to its module: the scope of its names, its commands
    pub fn kind(&self) -> FileKind {
        match self {
            File::Code(_) => FileKind::Code,
            File::Sandbox(_) => FileKind::Sandbox,
        }
    }

    /// `None` when the file could not be parsed up to its end
    pub fn end(&self) -> Option<&Token<EndOfInput>> {
        match self {
            File::Code(file) => file.end.as_ref(),
            File::Sandbox(file) => file.end.as_ref(),
        }
    }
}

impl From<FileCode> for File {
    fn from(file: FileCode) -> File {
        File::Code(file)
    }
}

impl From<FileSandbox> for File {
    fn from(file: FileSandbox) -> File {
        File::Sandbox(file)
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for File
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            File::Code(file) => file.pretty(b),
            File::Sandbox(file) => file.pretty(b),
        }
    }
}
