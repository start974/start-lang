//! Prints on a terminal: outputs on stdout, errors on stderr with their
//! place in the source (`startlang run`); gives the text of an error (the
//! TUI).

pub mod theme;

use ariadne::Cache;
use diagnostic::Diagnostic;
use diagnostic::printer::{ErrorPrinter, Sources};
use ir::location::SourceId;
use ir::printer::DocBuilder;
use ir::tir::Typed as _;
use ir::token::printer::{Pretty as IrPretty, Printer as IrPrinter};
use ir::value::{ExprHelp, TypeHelp, Values};
use ir::{kir, lir, pir, sir, tir, token};
use std::fmt;
use std::marker::PhantomData;

pub struct Printer {
    /// the width the IRs are laid out at
    width: usize,
    /// the digits of the numbers by groups of this size
    grouping: usize,
    /// the most digits before the point of a floating-point number written in
    /// full, the most zeros after it
    positive_exponent: usize,
    negative_exponent: usize,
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

impl Default for Printer {
    fn default() -> Self {
        Self::new()
    }
}

impl Printer {
    pub fn new() -> Self {
        Self {
            width: 80,
            grouping: 3,
            // those of Rust: `9900000000000000.0` but `1.0e16`, `0.0001` but
            // `9.0e-5`
            positive_exponent: 16,
            negative_exponent: 3,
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

    /// the printer for the IR of the annotations `A`
    pub fn look<A>(&self) -> Look<'_, A>
    where
        A: Themed,
    {
        Look::new(self)
    }

    /// exit code so far
    pub fn code(&self) -> i32 {
        self.code
    }

    /// the exit code of a program that ran without error: its own
    pub fn exit_with(&mut self, code: u8) {
        self.code = code.into();
    }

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

    /// what `print` prints, between the lines `START` and `END`, with
    /// the `name` of the IR
    fn section(name: &str, print: impl FnOnce()) {
        println!("================== START {name} ===================");
        print();
        println!("=================== END {name} ====================");
    }

    /// the tokens on stdout if `debug` (`--debug lexing`)
    pub fn debug_tokens(&self, debug: bool, tokens: &token::TokenStream) {
        if debug {
            Self::section("token", || {
                self.println_token(tokens);
            });
        }
    }

    /// `pir` on stdout if `debug` (`--debug parsing`)
    pub fn debug_pir(&self, debug: bool, pir: &pir::File) {
        if debug {
            Self::section("pir", || {
                self.println_pir(pir);
            });
        }
    }

    /// `sir` on stdout if `debug` (`--debug lowering`)
    pub fn debug_sir(&self, debug: bool, sir: &sir::File) {
        if debug {
            Self::section("sir", || {
                self.println_sir(sir);
            });
        }
    }

    /// the dependency graph on stdout if `debug` (`--debug dependencies`)
    pub fn debug_dependencies(&self, debug: bool, dependencies: &kir::Dependencies) {
        if debug {
            Self::section("dependencies", || {
                self.println_kir(dependencies);
            });
        }
    }

    /// a module of `kir` on stdout if `debug` (`--debug resolution`,
    /// `inference`), its names its own
    pub fn debug_kir(&self, debug: bool, kir: &kir::Module) {
        if debug {
            Self::section("kir", || {
                Look::<kir::printer::Ann>::new(self)
                    .with_aux(kir)
                    .println(kir);
            });
        }
    }

    /// a module of `tir` on stdout if `debug` (`--debug type-checking`), its
    /// names its own
    pub fn debug_tir(&self, debug: bool, tir: &tir::Module) {
        if debug {
            Self::section("tir", || {
                Look::<tir::printer::Ann>::new(self)
                    .with_aux(tir)
                    .println(tir);
            });
        }
    }

    /// a module of `lir` on stdout if `debug` (`--debug codegen`)
    pub fn debug_lir(&self, debug: bool, lir: &lir::Module) {
        if debug {
            Self::section("lir", || {
                self.println_lir(lir);
            });
        }
    }

    /// the text of `x`, in the look of the theme of its IR
    pub fn string_of<'p, A, P>(&'p self, x: &P) -> String
    where
        A: Themed,
        P: IrPretty<Look<'p, A>>,
    {
        Look::new(self).string_of(x)
    }

    /// the text of `x`, a node of `token`, in the look of its theme
    pub fn string_of_token<'p, P>(&'p self, x: &P) -> String
    where
        P: IrPretty<Look<'p, token::printer::Ann>>,
    {
        self.string_of::<token::printer::Ann, _>(x)
    }

    /// `x`, a node of `token`, on stdout, then a newline, in the look of its theme
    pub fn println_token<'p, P>(&'p self, x: &P)
    where
        P: IrPretty<Look<'p, token::printer::Ann>>,
    {
        println!("{}", self.string_of_token(x));
    }

    /// the text of `x`, a node of `pir`, in the look of its theme
    pub fn string_of_pir<'p, P>(&'p self, x: &P) -> String
    where
        P: IrPretty<Look<'p, pir::printer::Ann>>,
    {
        self.string_of::<pir::printer::Ann, _>(x)
    }

    /// `x`, a node of `pir`, on stdout, then a newline, in the look of its theme
    pub fn println_pir<'p, P>(&'p self, x: &P)
    where
        P: IrPretty<Look<'p, pir::printer::Ann>>,
    {
        println!("{}", self.string_of_pir(x));
    }

    /// the text of `x`, a node of `sir`, in the look of its theme
    pub fn string_of_sir<'p, P>(&'p self, x: &P) -> String
    where
        P: IrPretty<Look<'p, sir::printer::Ann>>,
    {
        self.string_of::<sir::printer::Ann, _>(x)
    }

    /// `x`, a node of `sir`, on stdout, then a newline, in the look of its theme
    pub fn println_sir<'p, P>(&'p self, x: &P)
    where
        P: IrPretty<Look<'p, sir::printer::Ann>>,
    {
        println!("{}", self.string_of_sir(x));
    }

    /// the text of `x`, a node of `kir`, in the look of its theme
    pub fn string_of_kir<'p, P>(&'p self, x: &P) -> String
    where
        P: IrPretty<Look<'p, kir::printer::Ann>>,
    {
        self.string_of::<kir::printer::Ann, _>(x)
    }

    /// `x`, a node of `kir`, on stdout, then a newline, in the look of its theme
    pub fn println_kir<'p, P>(&'p self, x: &P)
    where
        P: IrPretty<Look<'p, kir::printer::Ann>>,
    {
        println!("{}", self.string_of_kir(x));
    }

    /// the text of `x`, a node of `tir`, in the look of its theme
    pub fn string_of_tir<'p, P>(&'p self, x: &P) -> String
    where
        P: IrPretty<Look<'p, tir::printer::Ann>>,
    {
        self.string_of::<tir::printer::Ann, _>(x)
    }

    /// `x`, a node of `tir`, on stdout, then a newline, in the look of its theme
    pub fn println_tir<'p, P>(&'p self, x: &P)
    where
        P: IrPretty<Look<'p, tir::printer::Ann>>,
    {
        println!("{}", self.string_of_tir(x));
    }

    /// the text of `x`, a node of `lir`, in the look of its theme
    pub fn string_of_lir<'p, P>(&'p self, x: &P) -> String
    where
        P: IrPretty<Look<'p, lir::printer::Ann>>,
    {
        self.string_of::<lir::printer::Ann, _>(x)
    }

    /// `x`, a node of `lir`, on stdout, then a newline, in the look of its theme
    pub fn println_lir<'p, P>(&'p self, x: &P)
    where
        P: IrPretty<Look<'p, lir::printer::Ann>>,
    {
        println!("{}", self.string_of_lir(x));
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

/// what has a look in a theme of the printer: the annotations of an IR
pub trait Themed: Copy + 'static {
    /// write `text` in the look `self` has in the theme of its IR
    fn write(&self, printer: &Printer, text: &str, out: &mut impl fmt::Write) -> fmt::Result;
}

macro_rules! themed {
    ($($ann:ty => $theme:ident),* $(,)?) => {$(
        impl Themed for $ann {
            fn write(&self, printer: &Printer, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
                printer.$theme.write(self, text, out)
            }
        }
    )*};
}

themed! {
    ir::token::printer::Ann => token_theme,
    pir::printer::Ann => pir_theme,
    sir::printer::Ann => sir_theme,
    kir::printer::Ann => kir_theme,
    tir::printer::Ann => tir_theme,
    lir::printer::Ann => lir_theme,
}

/// the printer, for the IR of the annotations `Annot`: it builds its documents,
/// says how it wants the numbers written, lays them out at its width and
/// writes them in the look of the theme of the IR
pub struct Look<'p, Annot> {
    printer: &'p Printer,
    annot: PhantomData<fn(Annot)>,
}

impl<'p, Annot> Look<'p, Annot> {
    pub(crate) fn new(printer: &'p Printer) -> Look<'p, Annot> {
        Look {
            printer,
            annot: PhantomData,
        }
    }
}

impl<Annot> DocBuilder for Look<'_, Annot>
where
    Annot: Themed,
{
    type Annot = Annot;

    fn aux(&self) -> &() {
        &()
    }

    fn grouping(&self) -> usize {
        self.printer.grouping
    }

    fn positive_exponent(&self) -> usize {
        self.printer.positive_exponent
    }

    fn negative_exponent(&self) -> usize {
        self.printer.negative_exponent
    }
}

impl<Annot> IrPrinter for Look<'_, Annot>
where
    Annot: Themed,
{
    fn width(&self) -> usize {
        self.printer.width
    }

    fn write(&self, ann: &Annot, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        ann.write(self.printer, text, out)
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
