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
pub struct Session {
    /// definitions of the previous inputs
    passes: Passes,
    /// inputs run so far: the next one is `input n+1`
    inputs: usize,
    /// printer of the commands, their summaries and the errors of the inputs
    printer: Printer,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            passes: Passes::default(),
            inputs: 0,
            printer: Printer::new(),
        }
    }
}

impl Session {
    /// run `input` after the previous inputs, as a source of its own: each
    /// command formatted, with its summary under it; or the input as typed,
    /// with its errors (then nothing of it is kept)
    pub(super) fn run(&mut self, input: &str) -> Output {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Session {
        Session::default()
    }

    /// a part as plain text: `Code` / `Summary` / `Error`, and its text
    fn plain(part: &Part) -> (&'static str, String) {
        let text = |text: &Text| {
            text.lines
                .iter()
                .map(|line| {
                    line.spans
                        .iter()
                        .map(|span| span.content.as_ref())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        match part {
            Part::Code { text: code, .. } => ("Code", text(code)),
            Part::Summary(summary) => ("Summary", text(summary)),
            Part::Error(error) => ("Error", text(error)),
        }
    }

    /// the parts of `input`, run in `session`, as plain text
    fn parts(session: &mut Session, input: &str) -> Vec<(&'static str, String)> {
        session.run(input).parts.iter().map(plain).collect()
    }

    fn part(kind: &'static str, text: &str) -> (&'static str, String) {
        (kind, text.to_string())
    }

    #[test]
    fn each_command_formatted_with_its_summary() {
        let mut session = session();
        assert_eq!(
            parts(
                &mut session,
                "type   N:=u8\ndef a : N := 3\n#eval a #check a"
            ),
            [
                // a type definition has no summary
                part("Code", "type N := u8"),
                part("Code", "def a : N := 3"),
                // the type of `a` is the one `N` stands for
                part("Summary", "a : u8"),
                // each command, then its summary
                part("Code", "#eval a"),
                part("Summary", "3 : u8"),
                part("Code", "#check a"),
                part("Summary", "u8"),
            ]
        );
        assert_eq!(
            parts(&mut session, "(** the answer *)\ndef b := 42\n#help b"),
            [
                part("Code", "(** the answer *)\ndef b := 42"),
                part("Summary", "b : i32"),
                part("Code", "#help b"),
                part("Summary", "b : i32\n  the answer"),
            ]
        );
        // the type of a previous input, as written
        assert_eq!(
            parts(&mut session, "#help a"),
            [part("Code", "#help a"), part("Summary", "a : N")]
        );
    }

    #[test]
    fn line_numbers_going_on() {
        let mut session = session();
        let output = session.run("def a := 1\n#eval a");
        let firsts: Vec<_> = output
            .parts
            .iter()
            .filter_map(|part| match part {
                Part::Code { first, .. } => Some(*first),
                Part::Summary(_) | Part::Error(_) => None,
            })
            .collect();
        assert_eq!(firsts, [0, 1]);
    }

    #[test]
    fn each_input_its_own_source() {
        let mut session = session();
        assert_eq!(session.run("def a := 1").source, SourceId::Tui(1));
        // a definition of an input is used by the next ones
        let second = session.run("#eval a");
        assert_eq!(second.source, SourceId::Tui(2));
        assert!(matches!(second.parts.as_slice(), [_, Part::Summary(_)]));
    }

    #[test]
    fn errors_with_their_place_in_the_input() {
        let mut session = session();
        session.run("#eval 1");
        let parts = parts(&mut session, "def a := 3   #eval not_exits");
        // the input as typed, then its errors
        assert_eq!(parts[0], part("Code", "def a := 3   #eval not_exits"));
        let (kind, report) = &parts[1];
        assert_eq!(*kind, "Error");
        assert!(
            report.contains("[RES-002] Error: Name not found."),
            "{report}"
        );
        // in the second input, its first line
        assert!(report.contains("input_2:1:20"), "{report}");
        assert_eq!(parts.len(), 2);
    }

    #[test]
    fn input_with_an_error_is_forgotten() {
        let mut session = session();
        session.run("def a := 3 #eval not_exits");
        let parts = parts(&mut session, "#eval a");
        assert!(parts[1].1.contains("Variable a not found."), "{parts:?}");
    }
}
