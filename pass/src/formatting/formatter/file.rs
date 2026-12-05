//! The formatting of a file: a file of code, a sandbox and their commands.

use crate::formatting::Formatting;
use ir::pir::file;
use ir::pir::{self, Command, FileCode, FileSandbox};

// ============================================================================
// File
// ============================================================================

impl Formatting for pir::File {
    fn format(self) -> Self {
        match self {
            pir::File::Code(file) => file.format().into(),
            pir::File::Sandbox(file) => file.format().into(),
        }
    }
}

impl Formatting for FileCode {
    fn format(self) -> Self {
        FileCode {
            commands: self.commands.into_iter().map(Formatting::format).collect(),
            end: self.end.map(Formatting::format),
            ..self
        }
    }
}

impl Formatting for file::code::Command {
    fn format(self) -> Self {
        match self {
            file::code::Command::Definition(definition) => definition.format().into(),
            file::code::Command::Main(main) => main.format().into(),
        }
    }
}

impl Formatting for FileSandbox {
    fn format(self) -> Self {
        FileSandbox {
            commands: self.commands.into_iter().map(Formatting::format).collect(),
            end: self.end.map(Formatting::format),
            ..self
        }
    }
}

impl Formatting for Command {
    fn format(self) -> Self {
        match self {
            Command::Query(query) => query.format().into(),
            Command::Definition(definition) => definition.format().into(),
        }
    }
}
