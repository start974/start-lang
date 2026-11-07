//! `startlang run <file>`: every pass on the file.

use crate::compile::{Compiled, evaluate, outputs};
use crate::error;
use crate::printer::Printer;
use errors::Errors;
use ir::location::SourceId;
use pass::codegen::{self, Codegen};
use pass::lexer::{self, Lexer};
use pass::lowering::{self, Lowerer};
use pass::parser::{self, Parser};
use pass::resolution::{self, Resolver};
use pass::typing::{self, Typer};
use pass::vm::Vm;
use pass::{Pass as _, Settings as _, SettingsBuilder as _};
use std::path::Path;

/// a phase whose IR `--debug` prints
#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq)]
pub enum Debug {
    Lexer,
    Parser,
    Lowering,
    Resolution,
    Typer,
    Codegen,
}

/// run the file at `path`, printing first the IRs of the phases in `debug`;
/// returns the exit code: the code of the only error, `1` for several, `0`
/// for none
pub fn run(path: &Path, debug: &[Debug]) -> i32 {
    let source = SourceId::File(path.to_path_buf());
    let mut printer = Printer::new(source.clone());
    let Ok(content) = std::fs::read_to_string(path) else {
        printer.fail(&error::read_file(path));
        return printer.code();
    };
    printer.set_content(content.clone());

    match compile(source, &content, debug) {
        Ok(compiled) => outputs(&compiled).for_each(|output| printer.output(&output)),
        Err(errs) => printer.errors(errs),
    }
    printer.code()
}

/// every pass on `text`, the passes in `debug` printing their IR; the next
/// pass only runs if there is no error
fn compile(source: SourceId, text: &str, debug: &[Debug]) -> Result<Compiled, Errors> {
    let on = |phase| debug.contains(&phase);
    let tokens =
        Lexer::new(lexer::Settings::builder().debug(on(Debug::Lexer)).build()).run(text)?;
    let pir = Parser::new(
        parser::Settings::builder()
            .source(source)
            .debug(on(Debug::Parser))
            .build(),
    )
    .run(&tokens)?;
    let sir = Lowerer::new(
        lowering::Settings::builder()
            .debug(on(Debug::Lowering))
            .build(),
    )
    .run(&pir)?;
    let kir = Resolver::new(
        resolution::Settings::builder()
            .debug(on(Debug::Resolution))
            .build(),
    )
    .run(&sir)?;
    let tir = Typer::new(typing::Settings::builder().debug(on(Debug::Typer)).build()).run(&kir)?;
    let mut codegen = Codegen::new(
        codegen::Settings::builder()
            .debug(on(Debug::Codegen))
            .build(),
    );
    let lir = codegen.run(&tir)?;
    let mut vm = Vm::new();
    vm.run(&lir)?;
    let values = evaluate(&codegen, &vm, &tir)?;
    Ok(Compiled { pir, tir, values })
}
