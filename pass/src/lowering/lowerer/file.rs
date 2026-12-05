//! `Lowering` of a file: a file of code, a sandbox and their commands.

use crate::lowering::error::MainMoreThanOnce;
use crate::lowering::{Error, Lowering};
use diagnostic::Partial;
use ir::location::Spanned;
use ir::token::Trivia;
use ir::{pir, sir};

// ============================================================================
// File
// ============================================================================

/// a file of code or a sandbox, each as its own kind
impl Lowering for pir::File {
    type Output = sir::File;

    fn lower(&self) -> Partial<sir::File, Error> {
        match self {
            pir::File::Code(file) => file.lower(),
            pir::File::Sandbox(file) => file.lower(),
        }
    }
}

/// its documentation, its definitions and its `main`; a `main` after the first one is an
/// error (004), left out
impl Lowering for pir::FileCode {
    type Output = sir::File;

    fn lower(&self) -> Partial<sir::File, Error> {
        let first = match (self.commands.first(), &self.end) {
            (Some(cmd), _) => cmd.leading(),
            (None, Some(end)) => end.leading(),
            (None, None) => &[][..],
        };
        let mut code = sir::Code::default();
        let mut errors = Vec::new();
        self.commands.iter().for_each(|cmd| match cmd {
            pir::file::code::Command::Definition(def) => {
                let (lowered, errs): (_, Vec<_>) = def.lower().into();
                code.definitions.push(lowered);
                errors.extend(errs);
            }
            pir::file::code::Command::Main(main) => {
                let (lowered, errs): (_, Vec<_>) = main.lower().into();
                errors.extend(errs);
                match code.main {
                    None => code.main = Some(lowered),
                    Some(_) => {
                        errors.push(Error::MainMoreThanOnce(MainMoreThanOnce::new(main.span())))
                    }
                }
            }
        });
        Partial::ok(sir::File {
            source: self.source.clone(),
            module_doc: module_documentation(first),
            content: sir::Content::Code(code),
        })
        .with_errors(errors)
    }
}

/// its documentation and its commands, in source order
impl Lowering for pir::FileSandbox {
    type Output = sir::File;

    fn lower(&self) -> Partial<sir::File, Error> {
        let first = match (self.commands.first(), &self.end) {
            (Some(cmd), _) => cmd.leading(),
            (None, Some(end)) => end.leading(),
            (None, None) => &[][..],
        };
        (self.commands.iter())
            .map(Lowering::lower)
            .collect::<Partial<Vec<_>, _>>()
            .map(|commands| sir::Content::Sandbox(sir::Sandbox { commands }))
            .map(|content| sir::File {
                source: self.source.clone(),
                module_doc: module_documentation(first),
                content,
            })
    }
}

/// the first documentation comment of the file, if a blank line follows it
fn module_documentation(leading: &[Trivia]) -> Option<sir::Documentation> {
    let first = leading
        .iter()
        .position(|item| matches!(item, Trivia::DocComment(_)))?;
    match (&leading[first], leading.get(first + 1)) {
        (Trivia::DocComment(doc), Some(Trivia::BlankLines(_))) => Some(doc.lower().get()),
        _ => None,
    }
}

// ============================================================================
// Command
// ============================================================================

/// the keyword variant dropped, the documentation of a definition kept
impl Lowering for pir::Command {
    type Output = sir::Command;

    fn lower(&self) -> Partial<sir::Command, Error> {
        match self {
            pir::Command::Query(query) => query.lower().map(sir::Command::from),
            pir::Command::Definition(def) => def.lower().map(sir::Command::from),
        }
    }
}
