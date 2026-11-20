//! Prints on a terminal: outputs on stdout, errors on stderr with their
//! place in the source (`startlang run`); gives the text of an error (the
//! TUI).

pub mod theme;

use ariadne::Cache;
use diagnostic::Diagnostic;
use diagnostic::printer::{ErrorPrinter, Sources};
use ir::location::SourceId;
use ir::tir::Typed as _;
use ir::token::printer::{Pretty as IrPretty, Printer as IrPrinter};
use ir::{kir, lir, pir, sir, tir};
use pass::execution::Values;
use std::fmt;

pub struct Printer {
    /// the width the IRs are laid out at
    width: usize,
    /// look of the tokens
    token_theme: theme::token::Theme,
    /// look of `pir`
    pir_theme: theme::pir::Theme,
    /// look of `sir`
    sir_theme: theme::sir::Theme,
    /// look of `kir`
    kir_theme: theme::kir::Theme,
    /// look of `tir`
    tir_theme: theme::tir::Theme,
    /// look of `lir`
    lir_theme: theme::lir::Theme,
    /// look of the errors
    error_theme: theme::error::Theme,
    /// exit code so far: the code of the only error, `1` for several
    code: i32,
    /// the sources of the errors
    sources: Sources,
}

impl Printer {
    pub fn new() -> Self {
        Self {
            width: 80,
            token_theme: theme::token::Theme::colored(),
            pir_theme: theme::pir::Theme::colored(),
            sir_theme: theme::sir::Theme::colored(),
            kir_theme: theme::kir::Theme::colored(),
            tir_theme: theme::tir::Theme::colored(),
            lir_theme: theme::lir::Theme::colored(),
            error_theme: theme::error::Theme::colored(),
            code: 0,
            sources: Sources::default(),
        }
    }

    /// exit code so far
    pub fn code(&self) -> i32 {
        self.code
    }

    /// the value, type or help each command of `tir` asks for, in order
    pub fn outputs(&self, tir: &tir::Module, values: &Values) {
        for cmd in tir.commands() {
            match cmd {
                tir::Command::DefineExpr(_) | tir::Command::DefineType(_) => {}
                tir::Command::Eval(id) => self.println(values.get(*id)),
                tir::Command::TypeOf(id) => self.println(&tir[*id].ty()),
                tir::Command::HelpExpr(var) => self.println(&tir::ExprHelp {
                    def: &tir[var.value],
                    names: tir,
                }),
                tir::Command::HelpType(var) => self.println(&tir::TypeHelp {
                    def: &tir[var.value],
                    names: tir,
                }),
            }
        }
    }

    /// print the IR `x` on stdout if `debug` (`--debug`): the tokens, `pir`,
    /// `sir`, `kir`, `tir` or `lir`, in the look of its theme
    pub fn debug_ir<P>(&self, debug: bool, x: &P)
    where
        Self: IrPrinter<P::Ann>,
        P: IrPretty,
    {
        if debug {
            self.println(x);
        }
    }

    /// as `debug_ir`, `value` printed with the `names` of its definitions:
    /// `kir`, `tir`
    pub fn debug_in<T, N>(&self, debug: bool, value: &T, names: &N)
    where
        Self: IrPrinter<T::Ann>,
        T: kir::printer::PrettyIn,
        N: kir::Names + ?Sized,
    {
        self.debug_ir(debug, &kir::printer::In { value, names });
    }

    /// text of an error, with its place in the source, read in the cache
    pub fn render_error<D>(&self, err: &D, source: &SourceId) -> String
    where
        D: Diagnostic + ?Sized,
    {
        ErrorPrinter::render(self, err, source)
    }

    /// print every error of `source`, read in the cache
    pub fn errors<D>(&mut self, mut errs: Vec<D>, source: &SourceId)
    where
        D: Diagnostic,
    {
        // in source order (stable: same place keeps the pass order)
        errs.sort_by_key(|err| err.span());
        for err in &errs {
            self.fail(err, source);
        }
    }

    /// print the error of `source`, read in the cache, and update the exit
    /// code
    pub fn fail<D>(&mut self, err: &D, source: &SourceId)
    where
        D: Diagnostic + ?Sized,
    {
        self.eprint(err, source);
        self.code = if self.code == 0 { err.code().into() } else { 1 };
    }
}

/// the tokens, at the width of the printer, in the look of their theme
impl IrPrinter<ir::token::printer::Ann> for Printer {
    fn width(&self) -> usize {
        self.width
    }

    fn write(
        &self,
        ann: &ir::token::printer::Ann,
        text: &str,
        out: &mut impl fmt::Write,
    ) -> fmt::Result {
        self.token_theme.write(ann, text, out)
    }
}

/// `pir`, as the tokens
impl IrPrinter<pir::printer::Ann> for Printer {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &pir::printer::Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        self.pir_theme.write(ann, text, out)
    }
}

/// `sir`, as the tokens
impl IrPrinter<sir::printer::Ann> for Printer {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &sir::printer::Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        self.sir_theme.write(ann, text, out)
    }
}

/// `kir`, as the tokens
impl IrPrinter<kir::printer::Ann> for Printer {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &kir::printer::Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        self.kir_theme.write(ann, text, out)
    }
}

/// `tir`, as the tokens
impl IrPrinter<tir::printer::Ann> for Printer {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &tir::printer::Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        self.tir_theme.write(ann, text, out)
    }
}

/// `lir`, as the tokens
impl IrPrinter<lir::printer::Ann> for Printer {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &lir::printer::Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        self.lir_theme.write(ann, text, out)
    }
}

/// the errors in the look of their theme
impl ErrorPrinter for Printer {
    fn write(
        &self,
        ann: &diagnostic::printer::Ann,
        text: &str,
        out: &mut impl fmt::Write,
    ) -> fmt::Result {
        self.error_theme.write(ann, text, out)
    }

    fn label(&self) -> ariadne::Color {
        self.error_theme.label()
    }

    fn colored(&self) -> bool {
        self.error_theme.is_colored()
    }

    fn bullets(&self) -> &[char] {
        self.error_theme.bullets()
    }

    fn cache(&self) -> impl Cache<SourceId> + '_ {
        &self.sources
    }

    fn add_source(&mut self, id: SourceId, content: &str) {
        self.sources.add(id, content);
    }
}
