//! The passes on a file, one after the other: the next pass only runs if there
//! is no error.

use super::{Compiler, Error, MissingMain};
use ir::location::{FileKind, SourceId};
use ir::value::Values;
use ir::{kir, lir, pir, sir, tir};
use pass::codegen::Generating as _;
use pass::execution::{Executing as _, Vm};
use pass::inference::{Env, Infer as _};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, Resolving as _};
use pass::type_checking::{self, TypeChecking as _};

// ============================================================================
// Compiled
// ============================================================================

/// a file that went through every pass
pub(super) struct Compiled {
    pub(super) tir: tir::Module,
    /// the value of each `Eval`, by its id
    pub(super) values: Values,
}

// ============================================================================
// Phases
// ============================================================================

impl Compiler {
    /// every pass on the file; the next pass only runs if there is no error
    pub(super) fn compile(&self) -> Result<Compiled, Vec<Error>> {
        let pir = self.parse()?;
        let sir = self.lower(pir)?;
        let kir = self.resolve(sir)?;
        let kir = self.infer(kir)?;
        let tir = self.type_check(kir)?;
        self.check_main(&tir)?;
        let lir = self.codegen(&tir);
        let values = lir.execute(&mut Vm::default());
        Ok(Compiled { tir, values })
    }

    /// lexing, then parsing: the errors of the lexing too
    fn parse(&self) -> Result<pir::File, Vec<Error>> {
        let tokens = self
            .content
            .lex(self.source.clone(), self.kind)
            .map_errors(Error::from)
            .inspect(|tokens| self.printer.debug_tokens(self.debug_lexing, tokens));
        let pir = Result::from(tokens.and_then(|tokens| tokens.parse()))?;
        self.printer.debug_pir(self.debug_parsing, &pir);
        Ok(pir)
    }

    fn lower(&self, pir: pir::File) -> Result<sir::File, Vec<Error>> {
        let sir = Result::from(pir.lower().map_errors(Error::from))?;
        self.printer.debug_sir(self.debug_lowering, &sir);
        Ok(sir)
    }

    fn resolve(&self, sir: sir::File) -> Result<kir::Module, Vec<Error>> {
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
        Ok(kir)
    }

    /// typed where the bodies give the type
    fn infer(&self, kir: kir::Module) -> Result<kir::Module, Vec<Error>> {
        Result::from(
            kir.infer(&Env::default())
                // even with errors: the definitions that could be typed
                .inspect(|kir| self.printer.debug_kir(self.debug_inference, kir))
                .map_errors(Error::from),
        )
    }

    fn type_check(&self, kir: kir::Module) -> Result<tir::Module, Vec<Error>> {
        let tir = (kir.type_check(&type_checking::Env::default()))
            .map_err(|errs| errs.into_iter().map(Error::from).collect::<Vec<_>>())?;
        self.printer.debug_tir(self.debug_type_checking, &tir);
        Ok(tir)
    }

    fn codegen(&self, tir: &tir::Module) -> lir::Module {
        let lir = tir.generate();
        self.printer.debug_lir(self.debug_codegen, &lir);
        lir
    }

    /// a file of code is run by its `main`: `RUN-002` without one
    fn check_main(&self, tir: &tir::Module) -> Result<(), Vec<Error>> {
        if self.kind != FileKind::Code || tir.main().is_some() {
            return Ok(());
        }
        let SourceId::File(path) = &self.source else {
            unreachable!("a file of code is read from a path")
        };
        Err(vec![MissingMain::new(path).into()])
    }
}
