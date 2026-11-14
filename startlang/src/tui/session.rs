//! A session of `startlang tui`, without terminal: each input goes through
//! every pass after the previous ones, and gives the parts of its frame: its
//! commands, each with its summary, or its errors.

use super::output::{Output, Part, styled};
use crate::compile::{Compiled, evaluate};
use crate::printer::Printer;
use errors::Errors;
use ir::location::SourceId;
use ir::tir::{Named as _, Typed as _};
use ir::{kir, pir, tir};
use pass::codegen::{Codegen, Generating as _};
use pass::execution::{Executing as _, Value, Vm};
use pass::inference::{Env, Inferring as _};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, ResolveShadowed as _};
use pass::type_checking::{self, TypeChecking as _};
use pp::StreamColored;
use pp::pretty::*;
use ratatui::text::Text;

// ============================================================================
// Session
// ============================================================================

/// the passes that keep what the previous inputs defined; a clone is a
/// snapshot, to go back to after an input with errors
#[derive(Clone, Default)]
struct Passes {
    /// the modules of the previous inputs
    resolver: resolution::Env<'static>,
    /// the types of the previous inputs, kept after the inference
    inference: Env<'static>,
    /// the types of the previous inputs, kept after the type checking
    type_checking: type_checking::Env<'static>,
    codegen: Codegen,
    vm: Vm,
}

impl Passes {
    /// every pass on `text`, after the previous inputs, and its commands as
    /// written (to format them); the next pass only runs if there is no error
    fn compile(&mut self, source: SourceId, text: &str) -> Result<(pir::File, Compiled), Errors> {
        let pir = text
            // content
            .lex(source)
            // tokens
            .and_then(|tokens| tokens.parse())
            .into_result()?;
        // kept to format the commands
        let tir = pir
            .lower()
            // sir
            .resolve_shadowed(&self.resolver)
            .into_result()
            // kir
            .map(|kir| kir.infer(&self.inference))
            .inspect(|kir| self.inference.keep(kir))
            .inspect(|kir| self.resolver.keep(kir.clone()))
            .and_then(|kir| kir.type_check(&self.type_checking))
            .inspect(|tir| self.type_checking.keep(tir))?;
        tir.generate(&mut self.codegen)
            // lir
            .and_then(|lir| lir.execute(&mut self.vm))?;
        let values = evaluate(&self.codegen, &self.vm, &tir)?;
        Ok((pir, Compiled { tir, values }))
    }
}

/// the inputs run so far, and what they defined
pub struct Session {
    /// definitions of the previous inputs
    passes: Passes,
    /// inputs run so far: the next one is `input n+1`
    inputs: usize,
    /// colors of the commands, summaries and errors (none when the output is
    /// not a terminal)
    theme: Theme,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            passes: Passes::default(),
            inputs: 0,
            theme: Theme::colored(),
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
            Ok((pir, compiled)) => self.commands(pir, compiled),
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
    fn commands(&self, pir: pir::File, compiled: Compiled) -> Vec<Part> {
        let Compiled { tir, values } = compiled;
        let mut values = values.iter().cloned();
        let mut typed = tir.commands().iter();
        pir.commands
            .into_iter()
            .scan(0, |first, command| {
                let code = Part::Code {
                    first: *first,
                    text: styled(&command.make_string(&self.theme)),
                };
                *first += code.height() as usize;
                let summary = typed
                    .next()
                    .and_then(|typed| self.summary(&tir, typed, &mut values));
                Some(std::iter::once(code).chain(summary))
            })
            .flatten()
            .collect()
    }

    /// the summary of a command of `tir`: `a : nat`, `3 : nat` (an `Eval`
    /// takes the next value of `values`), `nat`, or the help (of a
    /// definition of any input); none for a type definition
    fn summary(
        &self,
        tir: &tir::Module,
        command: &tir::Command,
        values: &mut impl Iterator<Item = Value>,
    ) -> Option<Part> {
        let theme = &self.theme;
        let resolver = &self.passes.resolver;
        let text = match command.kind() {
            tir::CommandKind::DefineType(_) | tir::CommandKind::LeftOut(_) => return None,
            tir::CommandKind::DefineExpr(id) => {
                let def = &tir[*id];
                render(typed(theme.def_var(&def.name()), def.ty(), theme), theme)
            }
            tir::CommandKind::Eval(id) => {
                let value = values.next().expect("the vm computes a value per Eval");
                render(typed(value.pretty(theme), tir[*id].ty(), theme), theme)
            }
            tir::CommandKind::TypeOf(id) => tir[*id].ty().make_string(theme),
            tir::CommandKind::HelpExpr(var) => kir::ExprHelp {
                def: (resolver.def_expr(var.value)).expect("a definition of a kept input"),
                names: resolver,
            }
            .make_string(theme),
            tir::CommandKind::HelpType(var) => kir::TypeHelp {
                def: (resolver.def_type(var.value)).expect("a definition of a kept input"),
                names: resolver,
            }
            .make_string(theme),
        };
        Some(Part::Summary(styled(&text)))
    }

    /// the input as typed (it may not parse), then its errors in source
    /// order, with their place in it
    fn failure(&self, source: &SourceId, input: &str, errors: Errors) -> Vec<Part> {
        let mut printer = Printer::new(source.clone()).with_theme(self.theme.clone());
        printer.set_content(input);
        let report: String = errors
            .sorted()
            .into_iter()
            .map(|err| printer.render_error(&err))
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
fn typed<'a>(doc: Doc<'a>, ty: &'a tir::Type, theme: &Theme) -> Doc<'a> {
    doc.append(Doc::space())
        .append(theme.operator(&":"))
        .append(Doc::space())
        .append(ty.pretty(theme))
}

/// the text of `doc`, in the colors of `theme`
fn render(doc: Doc<'_>, theme: &Theme) -> String {
    let mut text = String::new();
    doc.render_raw(theme.width, &mut StreamColored::new(&mut text))
        .expect("writing to a String cannot fail");
    text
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
                "Type   N:=nat.\nDef a : N := 3.\n$ a. TypeOf a."
            ),
            [
                // a type definition has no summary
                part("Code", "Type N := nat."),
                part("Code", "Def a : N := 3."),
                // the type of `a` is the one `N` stands for
                part("Summary", "a : nat"),
                // the command as written (`$`, not `Eval`)
                part("Code", "$ a."),
                part("Summary", "3 : nat"),
                part("Code", "TypeOf a."),
                part("Summary", "nat"),
            ]
        );
        assert_eq!(
            parts(&mut session, "(** the answer *)\nDef b := 42.\nHelp b."),
            [
                part("Code", "(** the answer *)\nDef b := 42."),
                part("Summary", "b : nat"),
                part("Code", "Help b."),
                part("Summary", "b : nat\n  the answer"),
            ]
        );
        // the type of a previous input, as written
        assert_eq!(
            parts(&mut session, "Help a."),
            [part("Code", "Help a."), part("Summary", "a : N")]
        );
    }

    #[test]
    fn line_numbers_going_on() {
        let mut session = session();
        let output = session.run("Def a := 1.\nEval a.");
        let firsts: Vec<_> = output
            .parts
            .iter()
            .filter_map(|part| match part {
                Part::Code { first, .. } => Some(*first),
                _ => None,
            })
            .collect();
        assert_eq!(firsts, [0, 1]);
    }

    #[test]
    fn each_input_its_own_source() {
        let mut session = session();
        assert_eq!(session.run("Def a := 1.").source, SourceId::Tui(1));
        // a definition of an input is used by the next ones
        let second = session.run("Eval a.");
        assert_eq!(second.source, SourceId::Tui(2));
        assert!(matches!(second.parts.as_slice(), [_, Part::Summary(_)]));
    }

    #[test]
    fn errors_with_their_place_in_the_input() {
        let mut session = session();
        session.run("Eval 1.");
        let parts = parts(&mut session, "Def a := 3.   Eval not_exits.");
        // the input as typed, then its errors
        assert_eq!(parts[0], part("Code", "Def a := 3.   Eval not_exits."));
        let (kind, report) = &parts[1];
        assert_eq!(*kind, "Error");
        assert!(report.contains("[301] Error: Name not found."), "{report}");
        // in the second input, its first line
        assert!(report.contains("input-2:1:20"), "{report}");
        assert_eq!(parts.len(), 2);
    }

    #[test]
    fn input_with_an_error_is_forgotten() {
        let mut session = session();
        session.run("Def a := 3. Eval not_exits.");
        let parts = parts(&mut session, "Eval a.");
        assert!(parts[1].1.contains("Variable a not found."), "{parts:?}");
    }
}
