//! A session of `startlang tui`, without terminal: each input goes through
//! every pass after the previous ones, and gives the parts of its frame: its
//! commands, each with its summary, or its errors.

use super::Error;
use super::output::{Output, Part, styled};
use crate::printer::Printer;
use diagnostic::ResultErrors as _;
use ir::location::FileKind;
use ir::location::{SourceId, Spanned as _};
use ir::pir::printer::Printer as _;
use ir::printer::DocBuilder;
use ir::tir::printer::{Ann, Doc, Pretty as _};
use ir::tir::{Named as _, Typed as _};
use ir::value::{ExprHelp, TypeHelp, Values};
use ir::{pir, tir};
use pass::codegen::Generating as _;
use pass::execution::{Executing as _, Vm};
use pass::inference::{Env, Infer as _};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, Resolving as _};
use pass::type_checking::{self, TypeChecking as _};
use ratatui::text::Text;

// ============================================================================
// Session
// ============================================================================

/// the passes that keep what the previous inputs defined; a clone is a
/// snapshot, to go back to after an input with errors
#[derive(Clone, Default)]
struct Passes {
    /// the modules of the previous inputs
    resolver: resolution::Env,
    /// the types of the previous inputs, kept after the inference
    inference: Env<'static>,
    /// the types of the previous inputs, kept after the type checking
    type_checking: type_checking::Env<'static>,
    vm: Vm,
}

/// what an input gives: its commands as written, and typed with their values
struct Compiled {
    pir: pir::File,
    tir: tir::Module,
    /// the value of each `Eval`, by its id
    values: Values,
}

impl Passes {
    /// every pass on `text`, after the previous inputs, and its commands as
    /// written (to format them); the next pass only runs if there is no error
    fn compile(&mut self, source: SourceId, text: &str) -> Result<Compiled, Vec<Error>> {
        // lexing
        let tokens = text.lex(source, FileKind::Sandbox).map_errors(Error::from);
        // parsing
        let pir = Result::from(tokens.and_then(|tokens| tokens.parse()))?;
        // lowering
        let sir = Result::from(pir.lower().map_errors(Error::from));
        // resolution
        let kir = sir.then(|sir| Result::from(sir.resolve(&self.resolver)));
        // inference
        let kir = kir
            .and_then(|kir| Result::from(kir.infer(&self.inference).map_errors(Error::from)))
            .inspect(|kir| self.inference.keep(kir))
            .inspect(|kir| self.resolver.keep(kir.clone()));
        // type checking, kept to format the commands
        let tir = kir
            .then(|kir| kir.type_check(&self.type_checking))
            .inspect(|tir| self.type_checking.keep(tir))?;
        // codegen
        let lir = tir.generate();
        // execution
        let values = lir.execute(&mut self.vm);
        Ok(Compiled { pir, tir, values })
    }
}

/// the inputs run so far, and what they defined
#[derive(Default)]
pub struct Session {
    /// definitions of the previous inputs
    passes: Passes,
    /// inputs run so far: the next one is `input n+1`
    inputs: usize,
    /// printer of the commands, their summaries and the errors of the inputs
    printer: Printer,
}

impl Session {
    /// run `input` after the previous inputs, as a source of its own: each
    /// command formatted, with its summary under it; or the input as typed,
    /// with its errors (then nothing of it is kept)
    pub fn run(&mut self, input: &str) -> Output {
        self.inputs += 1;
        let source = SourceId::Tui(self.inputs);
        let before = self.passes.clone();
        let parts = match self.passes.compile(source.clone(), input) {
            Ok(compiled) => self.commands(compiled),
            Err(errors) => {
                self.passes = before;
                self.failure(&source, input, errors)
            }
        };
        Output { source, parts }
    }

    /// each command of `pir` formatted (the line numbers going on from one to the
    /// next), then the summary of its typed command, if it has one: the
    /// input has no error, so the typed commands come in order, one per
    /// command
    fn commands(&self, compiled: Compiled) -> Vec<Part> {
        let Compiled { pir, tir, values } = compiled;
        let pir::File::Sandbox(sandbox) = pir else {
            unreachable!("an input of the TUI is a sandbox")
        };
        let mut typed = tir.commands().iter();
        sandbox
            .commands
            .into_iter()
            .scan(0, |first, command| {
                let code = Part::Code {
                    first: *first,
                    text: styled(&self.printer.string_of_pir(&command)),
                };
                *first += code.height() as usize;
                let summary = typed
                    .next()
                    .and_then(|typed| self.summary(&tir, typed, &values));
                Some(std::iter::once(code).chain(summary))
            })
            .flatten()
            .collect()
    }

    /// the summary of a command of `tir`: `a : i32`, `3 : i32` (the value
    /// of an `Eval` in `values`), `u8`, or the help (of a
    /// definition of any input); none for a type definition
    fn summary(&self, tir: &tir::Module, command: &tir::Command, values: &Values) -> Option<Part> {
        let resolver = &self.passes.resolver;
        let look = self.printer.look::<Ann>();
        let kept = "a definition of a kept input";
        let text = match command {
            tir::Command::DefineType(_) => return None,
            tir::Command::DefineExpr(id) => {
                let def = &tir[*id];
                let name = Doc::text(def.name()).annotate(Ann::DefinitionVariable);
                self.render(typed(&look, name, &def.ty()))
            }
            tir::Command::Eval(id) => {
                let value = values.get(*id).pretty(&look);
                self.render(typed(&look, value, &tir[*id].ty()))
            }
            tir::Command::TypeOf(id) => self.printer.string_of_tir(&tir[*id].ty()),
            tir::Command::HelpExpr(var) => {
                let def = resolver.def_expr(var.value).expect(kept);
                let help = ExprHelp::from_kir(def, resolver);
                self.printer.string_of_kir(&help)
            }
            tir::Command::HelpType(var) => {
                let def = resolver.def_type(var.value).expect(kept);
                let help = TypeHelp::from_kir(def, resolver);
                self.printer.string_of_kir(&help)
            }
        };
        Some(Part::Summary(styled(&text)))
    }

    /// the text of `doc`, in the look of `tir`
    fn render(&self, doc: Doc<'_>) -> String {
        let mut text = String::new();
        self.printer
            .look::<Ann>()
            .render(&doc, &mut text)
            .expect("writing to a String cannot fail");
        text
    }

    /// the input as typed (it may not parse), then its errors in source
    /// order, with their place in it
    fn failure(&mut self, source: &SourceId, input: &str, mut errors: Vec<Error>) -> Vec<Part> {
        diagnostic::printer::ErrorPrinter::add_source(&mut self.printer, source.clone(), input);
        // in source order (stable: same place keeps the pass order)
        errors.sort_by_key(|err| err.span());
        let report: String = errors
            .iter()
            .map(|err| self.printer.render_error(err, source))
            .collect();
        vec![
            Part::Code {
                first: 0,
                text: Text::raw(input.to_string()),
            },
            Part::Error(styled(&report)),
        ]
    }
}

/// `doc : ty`
fn typed<'a, B>(b: &B, doc: Doc<'a>, ty: &'a tir::Type) -> Doc<'a>
where
    B: DocBuilder<Annot = Ann>,
{
    doc.append(Doc::space())
        .append(Doc::text(":").annotate(Ann::Operator))
        .append(Doc::space())
        .append(ty.pretty(b))
}
