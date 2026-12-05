//! The `Compiler` of a file: its text, its printer and the phases `--debug` asks
//! for; it runs the passes and prints their outputs and errors.

use super::phases::Compiled;
use super::{Debug, Error};
use crate::printer::Printer;
use diagnostic::printer::ErrorPrinter as _;
use ir::location::{FileKind, SourceId};
use ir::value::Value;
use pass::common;
use std::path::Path;

// ============================================================================
// Compiler
// ============================================================================

/// every pass on the file `source`, whose text is `content`; `printer`
/// prints its outputs, its errors and the IRs of the phases asked by
/// `--debug`
pub struct Compiler {
    pub(super) source: SourceId,
    pub(super) kind: FileKind,
    pub(super) content: String,
    pub(super) printer: Printer,
    pub debug_lexing: bool,
    pub debug_parsing: bool,
    pub debug_lowering: bool,
    pub debug_resolution: bool,
    pub debug_dependencies: bool,
    pub debug_inference: bool,
    pub debug_type_checking: bool,
    pub debug_codegen: bool,
}

impl Compiler {
    /// a compiler of the file at `path`, printing the IRs of the phases in
    /// `debug`; if its extension gives no kind or it cannot be read, its
    /// error is printed and the compiler has no text
    pub fn new(path: &Path, debug: &[Debug]) -> Self {
        let source = SourceId::File(path.to_path_buf());
        let mut printer = Printer::new();
        // nothing read yet: the errors of the file have no place in it
        printer.add_source(source.clone(), "");
        let (kind, content) = common::read(path).unwrap_or_else(|err| {
            printer.fail(&Error::from(err), &source);
            (FileKind::Sandbox, String::new())
        });
        printer.add_source(source.clone(), &content);
        let mut compiler = Self {
            source,
            kind,
            content,
            printer,
            debug_lexing: false,
            debug_parsing: false,
            debug_lowering: false,
            debug_resolution: false,
            debug_dependencies: false,
            debug_inference: false,
            debug_type_checking: false,
            debug_codegen: false,
        };
        debug.iter().for_each(|phase| match phase {
            Debug::Lexing => compiler.debug_lexing = true,
            Debug::Parsing => compiler.debug_parsing = true,
            Debug::Lowering => compiler.debug_lowering = true,
            Debug::Resolution => compiler.debug_resolution = true,
            Debug::Dependencies => compiler.debug_dependencies = true,
            Debug::Inference => compiler.debug_inference = true,
            Debug::TypeChecking => compiler.debug_type_checking = true,
            Debug::Codegen => compiler.debug_codegen = true,
        });
        compiler
    }

    /// compile the file, then print its outputs or its errors, unless there
    /// is already an error
    pub fn run(mut self) -> Self {
        if self.code() != 0 {
            return self;
        }
        match self.compile() {
            Ok(Compiled { tir, values }) => {
                self.printer.outputs(&tir, &values);
                // a file of code exits with the value of its `main`
                if let Some(Value::U8(code)) = tir.main().map(|id| values.get(id)) {
                    self.printer.exit_with(*code);
                }
            }
            Err(errs) => self.printer.errors(errs, &self.source),
        }
        self
    }

    /// exit code so far: the code of the only error, `1` for several, `0`
    /// for none
    pub fn code(&self) -> i32 {
        self.printer.code()
    }
}
