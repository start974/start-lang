//! The files of `pir`: a module and a type for each kind of file, a file of
//! code and a sandbox, each read with its own grammar; `File` is either one.

pub mod code;
pub mod sandbox;

pub use code::FileCode;
pub use sandbox::{Command, FileSandbox};

use crate::location::{FileKind, SourceId};
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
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
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::nil()
    }
}

/// the end of a file after its content: the comments before it on their own
/// line, as a command, if the file has a content
fn end_pretty<'a, Builder>(
    end: &'a Option<Token<EndOfInput>>,
    has_content: bool,
    b: &Builder,
) -> RcDoc<'a, Builder::Annot>
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>:
        AnnotateComment<'x, Builder::Annot> + AnnotateDocumentation<'x, Builder::Annot>,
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
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            File::Code(file) => file.pretty(b),
            File::Sandbox(file) => file.pretty(b),
        }
    }
}
