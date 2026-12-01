//! `startlang run <file>`: every pass on the file.

mod error;

pub use error::Error;

use crate::printer::Printer;
use diagnostic::printer::ErrorPrinter as _;
use ir::location::FileKind;
use ir::location::SourceId;
use ir::value::Values;
use ir::{kir, tir};
use pass::codegen::Generating as _;
use pass::common;
use pass::execution::{Executing as _, Vm};
use pass::inference::{Env, Infer as _};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, Resolving as _};
use pass::type_checking::{self, TypeChecking as _};
use std::path::Path;

/// a file that went through every pass
struct Compiled {
    tir: tir::Module,
    /// the value of each `Eval`, by its id
    values: Values,
}

/// a phase whose IR `--debug` prints
#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq)]
pub enum Debug {
    Lexing,
    Parsing,
    Lowering,
    Resolution,
    Dependencies,
    Inference,
    TypeChecking,
    Codegen,
}

/// run the file at `path`, printing first the IRs of the phases in `debug`;
/// returns the exit code: the code of the only error, `1` for several, `0`
/// for none
pub fn run(path: &Path, debug: &[Debug]) -> i32 {
    Compiler::new(path, debug).run().code()
}

/// every pass on the file `source`, whose text is `content`; `printer`
/// prints its outputs, its errors and the IRs of the phases asked by
/// `--debug`
struct Compiler {
    source: SourceId,
    kind: FileKind,
    content: String,
    printer: Printer,
    debug_lexing: bool,
    debug_parsing: bool,
    debug_lowering: bool,
    debug_resolution: bool,
    debug_dependencies: bool,
    debug_inference: bool,
    debug_type_checking: bool,
    debug_codegen: bool,
}

impl Compiler {
    /// a compiler of the file at `path`, printing the IRs of the phases in
    /// `debug`; if its extension gives no kind or it cannot be read, its
    /// error is printed and the compiler has no text
    fn new(path: &Path, debug: &[Debug]) -> Self {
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
    fn run(mut self) -> Self {
        if self.code() != 0 {
            return self;
        }
        match self.compile() {
            Ok(Compiled { tir, values }) => self.printer.outputs(&tir, &values),
            Err(errs) => self.printer.errors(errs, &self.source),
        }
        self
    }

    /// every pass on the file; the next pass only runs if there is no error
    fn compile(&self) -> Result<Compiled, Vec<Error>> {
        // lexing
        let tokens = self
            .content()
            .lex(self.source.clone(), self.kind)
            .map_errors(Error::from)
            .inspect(|tokens| self.printer.debug_tokens(self.debug_lexing, tokens));
        // parsing: the errors of the lexing too
        let pir = Result::from(tokens.and_then(|tokens| tokens.parse()))?;
        self.printer.debug_pir(self.debug_parsing, &pir);
        // lowering
        let sir = Result::from(pir.lower().map_errors(Error::from))?;
        self.printer.debug_sir(self.debug_lowering, &sir);
        // resolution
        let kir = Result::from(
            sir.resolve(&resolution::Env::default())
                // even with errors: the uses that could be resolved
                .inspect(|kir| {
                    let dependencies = kir::Dependencies(kir);
                    self.printer
                        .debug_dependencies(self.debug_dependencies, &dependencies);
                })
                .map_errors(Error::from),
        )?;
        self.printer.debug_kir(self.debug_resolution, &kir);
        // inference: typed where the bodies give the type
        let kir = Result::from(
            kir.infer(&Env::default())
                // even with errors: the definitions that could be typed
                .inspect(|kir| self.printer.debug_kir(self.debug_inference, kir))
                .map_errors(Error::from),
        )?;
        // type checking
        let tir = kir
            .type_check(&type_checking::Env::default())
            .map_err(|errs| errs.into_iter().map(Error::from).collect::<Vec<_>>())?;
        self.printer.debug_tir(self.debug_type_checking, &tir);
        // codegen
        let lir = tir.generate();
        self.printer.debug_lir(self.debug_codegen, &lir);
        // execution
        let values = lir.execute(&mut Vm::default());
        Ok(Compiled { tir, values })
    }

    /// exit code so far: the code of the only error, `1` for several, `0`
    /// for none
    fn code(&self) -> i32 {
        self.printer.code()
    }

    /// whole text of the file
    fn content(&self) -> &str {
        &self.content
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the phases `--debug` asked for, as set in the compiler of a file
    fn phases(debug: &[Debug]) -> [bool; 8] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cmd/run/phases.in/three.snbx");
        let compiler = Compiler::new(&path, debug);
        assert_eq!(compiler.code(), 0, "{} not read", path.display());
        [
            compiler.debug_lexing,
            compiler.debug_parsing,
            compiler.debug_lowering,
            compiler.debug_resolution,
            compiler.debug_dependencies,
            compiler.debug_inference,
            compiler.debug_type_checking,
            compiler.debug_codegen,
        ]
    }

    #[test]
    fn compiler_debugs_the_phases_asked() {
        assert_eq!(phases(&[]), [false; 8]);
        assert_eq!(
            phases(&[
                Debug::Lexing,
                Debug::Dependencies,
                Debug::Inference,
                Debug::TypeChecking
            ]),
            [true, false, false, false, true, true, true, false]
        );
    }

    #[test]
    fn no_run_without_a_kind() {
        for path in ["a.st", "a.txt", "a"] {
            let code = Compiler::new(Path::new(path), &[]).run().code();
            assert_eq!(code, 3, "{path}");
        }
    }

    #[test]
    fn no_run_without_the_file() {
        let code = Compiler::new(Path::new("missing.snbx"), &[Debug::Lexing])
            .run()
            .code();
        assert_ne!(code, 0);
    }
}
