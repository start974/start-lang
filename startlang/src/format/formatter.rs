//! The formatter of one file: read, lexed, parsed, formatted, then written, printed
//! or compared; the errors are reported on the way.

use super::error::WriteFile;
use super::{Error, Mode, diff::print_diff};
use crate::printer::Printer;
use diagnostic::Diagnostic as _;
use diagnostic::printer::ErrorPrinter as _;
use ir::location::{FileKind, SourceId};
use ir::pir::{
    self,
    printer::{PLAIN, Printer as _},
};
use pass::common;
use pass::formatting::Formatting as _;
use pass::lexing::Lexing as _;
use pass::parsing::Parsing as _;

use std::path::{Path, PathBuf};

// ============================================================================
// Formatter
// ============================================================================

/// the formatter of a file, with the errors it reports
pub struct Formatter {
    path: PathBuf,
    /// from the extension of `path`; `Sandbox` with an error (then the
    /// formatter does not run)
    kind: FileKind,
    content: String,
    pub err_code: i32,
    /// printer of the errors
    printer: Printer,
}

impl Formatter {
    /// make a new formatter
    pub fn new(path: &Path) -> Self {
        let mut formatter = Self {
            path: path.to_path_buf(),
            kind: FileKind::Sandbox,
            content: String::new(),
            err_code: 0,
            printer: Printer::new(),
        };
        // nothing read yet: the errors of the file have no place in it
        formatter.printer.add_source(formatter.source_id(), "");
        let (kind, content) = common::read(path).unwrap_or_else(|err| {
            formatter.fail(err.into());
            (FileKind::Sandbox, String::new())
        });
        formatter
            .printer
            .add_source(formatter.source_id(), &content);
        formatter.kind = kind;
        formatter.content = content;
        formatter
    }

    /// the id of the source of the file
    fn source_id(&self) -> SourceId {
        SourceId::File(self.path.clone())
    }

    /// fail with error
    pub fn fail(&mut self, error: Error) {
        self.printer.eprint(&error, &self.source_id());
        self.err_code = if self.err_code == 0 {
            error.code().into()
        } else {
            1
        };
    }

    /// lex and parse the whole content
    fn parse_content(&mut self) -> Option<pir::File> {
        // lexing
        let tokens = (self.content)
            .lex(self.source_id(), self.kind)
            .map_errors(Error::from);
        // parsing
        let parsed = Result::from(tokens.and_then(|tokens| tokens.parse()));
        match parsed {
            Ok(file) => Some(file),
            Err(errs) => {
                for err in errs {
                    self.fail(err);
                }
                None
            }
        }
    }

    /// run formatter with mode
    pub fn run(&mut self, mode: Mode) {
        if self.err_code != 0 {
            return;
        }
        let Some(pir_file) = self.parse_content() else {
            return;
        };
        // formatting
        let formatted = PLAIN.string_of(&pir_file.format());

        match mode {
            Mode::Overwrite => {
                if std::fs::write(&self.path, &formatted).is_err() {
                    self.fail(WriteFile::new(&self.path).into());
                }
            }
            Mode::Diff if print_diff(&self.content, &formatted) => {
                self.err_code = 1;
            }
            Mode::Print => print!("{formatted}"),
            _ => (),
        }
    }
}
