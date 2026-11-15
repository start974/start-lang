//! `startlang run <file>`: every pass on the file.

use crate::compile::{Compiled, evaluate, outputs};
use crate::error;
use crate::printer::Printer;
use errors::Errors;
use ir::location::SourceId;
use ir::token::TokenStream;
use ir::{kir, lir, pir, sir, tir};
use pass::codegen::{Codegen, Generating as _};
use pass::execution::{Executing as _, Vm};
use pass::inference::{Env, Inferring as _};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, Mode, Resolving as _};
use pass::type_checking::{self, TypeChecking as _};
use std::path::Path;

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
    /// `debug`; if the file cannot be read, its error is printed and the
    /// compiler has no text
    fn new(path: &Path, debug: &[Debug]) -> Self {
        let source = SourceId::File(path.to_path_buf());
        let mut printer = Printer::new(source.clone());
        let content = std::fs::read_to_string(path).unwrap_or_else(|_| {
            printer.fail(&error::read_file(path));
            String::new()
        });
        let mut compiler = Self {
            source,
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
            Ok(compiled) => outputs(&compiled).for_each(|output| self.printer.output(&output)),
            Err(errs) => {
                // the passes are done: the printer takes the text to show the errors in it
                self.printer.set_content(std::mem::take(&mut self.content));
                self.printer.errors(errs);
            }
        }
        self
    }

    /// every pass on the file; the next pass only runs if there is no error
    fn compile(&self) -> Result<Compiled, Errors> {
        let tir = self
            .content()
            // content
            .lex(self.source.clone())
            // tokens
            .inspect(|tokens| self.debug_lexing(tokens))
            .and_then(|tokens| tokens.parse())
            .into_result()
            // pir
            .inspect(|pir| self.debug_parsing(pir))
            .map(|pir| pir.lower())
            // sir
            .inspect(|sir| self.debug_lowering(sir))
            .and_then(|sir| {
                sir.resolve(Mode::Shadowed, &resolution::Env::default())
                    // even with errors: the uses that could be resolved
                    .inspect(|kir| self.debug_dependencies(kir))
                    .into_result()
            })
            // kir
            .inspect(|kir| self.debug_resolution(kir))
            .map(|kir| kir.infer(&Env::default()))
            // kir, typed where the bodies give the type
            .inspect(|kir| self.debug_inference(kir))
            .and_then(|kir| kir.type_check(&type_checking::Env::default()))
            // tir
            .inspect(|tir| self.debug_type_checking(tir))?;
        let mut codegen = Codegen::default();
        let mut vm = Vm::default();
        tir.generate(&mut codegen)
            // lir
            .inspect(|lir| self.debug_codegen(lir))
            .and_then(|lir| lir.execute(&mut vm))?;
        let values = evaluate(&codegen, &vm, &tir)?;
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

    /// print the tokens if `--debug lexing`
    #[inline]
    fn debug_lexing(&self, tokens: &TokenStream) {
        self.printer.debug(self.debug_lexing, tokens);
    }

    /// print the `pir` if `--debug parsing`
    #[inline]
    fn debug_parsing(&self, pir: &pir::File) {
        self.printer.debug(self.debug_parsing, pir);
    }

    /// print the `sir` if `--debug lowering`
    #[inline]
    fn debug_lowering(&self, sir: &sir::File) {
        self.printer.debug(self.debug_lowering, sir);
    }

    /// print the module if `--debug resolution`
    #[inline]
    fn debug_resolution(&self, module: &kir::Module) {
        let module = kir::In {
            value: module,
            names: module,
        };
        self.printer.debug(self.debug_resolution, &module);
    }

    /// print the dependency graph of the module, in dot, if `--debug
    /// dependencies`, even with errors
    #[inline]
    fn debug_dependencies(&self, module: &kir::Module) {
        self.printer
            .debug(self.debug_dependencies, &kir::Dependencies(module));
    }

    /// print the module if `--debug inference`
    #[inline]
    fn debug_inference(&self, module: &kir::Module) {
        let module = kir::In {
            value: module,
            names: module,
        };
        self.printer.debug(self.debug_inference, &module);
    }

    /// print the `tir` if `--debug type-checking`
    #[inline]
    fn debug_type_checking(&self, module: &tir::Module) {
        let module = tir::In {
            value: module,
            names: module,
        };
        self.printer.debug(self.debug_type_checking, &module);
    }

    /// print the `lir` if `--debug codegen`
    #[inline]
    fn debug_codegen(&self, lir: &lir::Module) {
        self.printer.debug(self.debug_codegen, lir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the phases `--debug` asked for, as set in the compiler of a file
    fn phases(debug: &[Debug]) -> [bool; 8] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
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
    fn no_run_without_the_file() {
        let code = Compiler::new(Path::new("missing.snbx"), &[Debug::Lexing])
            .run()
            .code();
        assert_ne!(code, 0);
    }
}
