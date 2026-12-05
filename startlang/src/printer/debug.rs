//! What the tool prints besides the errors: the outputs of the commands, and the
//! IRs `--debug` asks for.

use super::{Look, Printer};
use ir::printer::DocBuilder as _;
use ir::tir::Typed as _;
use ir::token::printer::Printer as _;
use ir::value::{ExprHelp, TypeHelp, Values};
use ir::{kir, lir, pir, sir, tir, token};

// ============================================================================
// Outputs
// ============================================================================

impl Printer {
    /// the value, type or help each command of `tir` asks for, in order
    pub fn outputs(&self, tir: &tir::Module, values: &Values) {
        for cmd in tir.commands() {
            match cmd {
                tir::Command::DefineExpr(_) | tir::Command::DefineType(_) => {}
                tir::Command::Eval(id) => self.println_tir(values.get(*id)),
                tir::Command::TypeOf(id) => self.println_tir(&tir[*id].ty()),
                tir::Command::HelpExpr(var) => {
                    let help = ExprHelp::from_tir(&tir[var.value], tir);
                    self.println_tir(&help)
                }
                tir::Command::HelpType(var) => {
                    let help = TypeHelp::from_tir(&tir[var.value], tir);
                    self.println_tir(&help)
                }
            }
        }
    }
}

// ============================================================================
// Debug
// ============================================================================

impl Printer {
    /// what `print` prints, between the lines `START` and `END`, with the
    /// `name` of the IR, if `debug`
    fn section(debug: bool, name: &str, print: impl FnOnce()) {
        if debug {
            println!("================== START {name} ===================");
            print();
            println!("=================== END {name} ====================");
        }
    }

    /// the tokens on stdout if `debug` (`--debug lexing`)
    pub fn debug_tokens(&self, debug: bool, tokens: &token::TokenStream) {
        Self::section(debug, "token", || self.println_token(tokens));
    }

    /// `pir` on stdout if `debug` (`--debug parsing`)
    pub fn debug_pir(&self, debug: bool, pir: &pir::File) {
        Self::section(debug, "pir", || self.println_pir(pir));
    }

    /// `sir` on stdout if `debug` (`--debug lowering`)
    pub fn debug_sir(&self, debug: bool, sir: &sir::File) {
        Self::section(debug, "sir", || self.println_sir(sir));
    }

    /// the dependency graph on stdout if `debug` (`--debug dependencies`)
    pub fn debug_dependencies(&self, debug: bool, dependencies: &kir::Dependencies) {
        Self::section(debug, "dependencies", || self.println_kir(dependencies));
    }

    /// a module of `kir` on stdout if `debug` (`--debug resolution`,
    /// `inference`), its names its own
    pub fn debug_kir(&self, debug: bool, kir: &kir::Module) {
        Self::section(debug, "kir", || {
            Look::<kir::printer::Ann>::new(self)
                .with_aux(kir)
                .println(kir)
        });
    }

    /// a module of `tir` on stdout if `debug` (`--debug type-checking`), its
    /// names its own
    pub fn debug_tir(&self, debug: bool, tir: &tir::Module) {
        Self::section(debug, "tir", || {
            Look::<tir::printer::Ann>::new(self)
                .with_aux(tir)
                .println(tir)
        });
    }

    /// a module of `lir` on stdout if `debug` (`--debug codegen`)
    pub fn debug_lir(&self, debug: bool, lir: &lir::Module) {
        Self::section(debug, "lir", || self.println_lir(lir));
    }
}
