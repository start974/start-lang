//! Prints on a terminal: outputs on stdout, errors on stderr with their
//! place in the source (`startlang run`); gives the text of an error (the
//! TUI).

pub mod theme;

use crate::compile::CommandOutput;
use ariadne::Source;
use errors::printer::ErrorPrinter;
use errors::{Error, Errors};
use ir::location::SourceId;
use ir::token::printer::{Pretty as IrPretty, Printer as IrPrinter};
use ir::{kir, lir, pir, sir, tir};
use pp::{Pretty, Theme};
use std::fmt;

pub struct Printer {
    source: SourceId,
    /// whole text of the source, to show the errors in it
    content: String,
    theme: Theme,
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
}

impl Printer {
    pub fn new(source: SourceId) -> Self {
        Self {
            source,
            content: String::new(),
            theme: Theme::colored(),
            width: 80,
            token_theme: theme::token::Theme::colored(),
            pir_theme: theme::pir::Theme::colored(),
            sir_theme: theme::sir::Theme::colored(),
            kir_theme: theme::kir::Theme::colored(),
            tir_theme: theme::tir::Theme::colored(),
            lir_theme: theme::lir::Theme::colored(),
            error_theme: theme::error::Theme::colored(),
            code: 0,
        }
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

    /// text of an error, with its place in the source
    pub fn render_error(&self, err: &Error) -> String {
        let cache = (self.source.clone(), Source::from(&self.content));
        ErrorPrinter::render_error(self, err, &self.source, cache)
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
        self.eprint(err, &self.source, &mut cache);
        self.code = if self.code == 0 { err.code() } else { 1 };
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
        ann: &errors::printer::Ann,
        text: &str,
        out: &mut impl fmt::Write,
    ) -> fmt::Result {
        self.error_theme.write(ann, text, out)
    }

    fn label(&self) -> Option<ariadne::Color> {
        self.error_theme.label()
    }
}
