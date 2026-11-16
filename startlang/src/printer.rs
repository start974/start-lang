//! Prints on a terminal: outputs on stdout, errors on stderr with their
//! place in the source (`startlang run`); gives the text of an error (the
//! TUI).

use crate::compile::CommandOutput;
use ariadne::Source;
use errors::{Error, Errors};
use ir::location::SourceId;
use ir::token::{TokenStream, printer::Printer as IrPrinter};
use ir::{kir, lir, pir, sir, tir};
use pp::{Pretty, Theme};

pub struct Printer {
    source: SourceId,
    /// whole text of the source, to show the errors in it
    content: String,
    theme: Theme,
    /// look of the tokens
    token_theme: crate::theme::token::Theme,
    /// look of `pir`
    pir_theme: crate::theme::pir::Theme,
    /// look of `sir`
    sir_theme: crate::theme::sir::Theme,
    /// look of `kir`
    kir_theme: crate::theme::kir::Theme,
    /// look of `tir`
    tir_theme: crate::theme::tir::Theme,
    /// look of `lir`
    lir_theme: crate::theme::lir::Theme,
    /// exit code so far: the code of the only error, `1` for several
    code: i32,
}

impl Printer {
    pub fn new(source: SourceId) -> Self {
        Self {
            source,
            content: String::new(),
            theme: Theme::colored(),
            token_theme: crate::theme::token::Theme::colored(),
            pir_theme: crate::theme::pir::Theme::colored(),
            sir_theme: crate::theme::sir::Theme::colored(),
            kir_theme: crate::theme::kir::Theme::colored(),
            tir_theme: crate::theme::tir::Theme::colored(),
            lir_theme: crate::theme::lir::Theme::colored(),
            code: 0,
        }
    }

    /// colors of the outputs and errors
    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// whole text of the source
    pub fn set_content(&mut self, content: impl Into<String>) {
        self.content = content.into();
    }

    /// exit code so far
    pub fn code(&self) -> i32 {
        self.code
    }

    pub fn output(&self, output: &CommandOutput<'_>) {
        match output {
            CommandOutput::Defined => {}
            CommandOutput::Value(value, _) => self.print(*value),
            CommandOutput::Type(ty, _) => self.print(*ty),
            CommandOutput::HelpExpr(help, _) => self.print(help),
            CommandOutput::HelpType(help, _) => self.print(help),
        }
    }

    fn print(&self, doc: &impl Pretty) {
        println!("{}", doc.make_string(&self.theme));
    }

    /// print the IR `doc` on stdout if `debug` (`--debug`)
    pub fn debug(&self, debug: bool, doc: &impl Pretty) {
        if debug {
            self.print(doc);
        }
    }

    /// print the tokens on stdout if `debug` (`--debug lexing`)
    pub fn debug_tokens(&self, debug: bool, tokens: &TokenStream) {
        if debug {
            IrPrinter::from(&self.token_theme).println(tokens);
        }
    }

    /// print `pir` on stdout if `debug` (`--debug parsing`)
    pub fn debug_pir(&self, debug: bool, pir: &pir::File) {
        if debug {
            IrPrinter::from(&self.pir_theme).println(pir);
        }
    }

    /// print `sir` on stdout if `debug` (`--debug lowering`)
    pub fn debug_sir(&self, debug: bool, sir: &sir::File) {
        if debug {
            IrPrinter::from(&self.sir_theme).println(sir);
        }
    }

    /// print the module `kir` on stdout if `debug` (`--debug resolution`,
    /// `--debug inference`)
    pub fn debug_kir(&self, debug: bool, kir: &kir::Module) {
        if debug {
            IrPrinter::from(&self.kir_theme).println(&kir::printer::In {
                value: kir,
                names: kir,
            });
        }
    }

    /// print the module `tir` on stdout if `debug` (`--debug type-checking`)
    pub fn debug_tir(&self, debug: bool, tir: &tir::Module) {
        if debug {
            IrPrinter::from(&self.tir_theme).println(&tir::printer::In {
                value: tir,
                names: tir,
            });
        }
    }

    /// print `lir` on stdout if `debug` (`--debug codegen`)
    pub fn debug_lir(&self, debug: bool, lir: &lir::Module) {
        if debug {
            IrPrinter::from(&self.lir_theme).println(lir);
        }
    }

    /// text of an error, with its place in the source
    pub fn render_error(&self, err: &Error) -> String {
        let cache = (self.source.clone(), Source::from(&self.content));
        err.render(&self.source, &self.theme, cache)
    }

    /// print every error
    pub fn errors(&mut self, errs: Errors) {
        for err in errs.sorted() {
            self.fail(&err);
        }
    }

    /// print the error and update the exit code
    pub fn fail(&mut self, err: &Error) {
        let mut cache = (self.source.clone(), Source::from(&self.content));
        err.eprint(&self.source, &self.theme, &mut cache);
        self.code = if self.code == 0 { err.code() } else { 1 };
    }
}
