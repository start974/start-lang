//! A text that went through every pass, and its outputs, for the tools that
//! run it (`run`, TUI, LSP); each tool builds its passes itself (the formatter
//! only lexes and parses).

use crate::error;
use diagnostic::{Error, Errors};
use ir::location::{FileKind, SourceId, Span, Spanned};
use ir::tir::{self, Typed as _};
use pass::codegen::Generating as _;
use pass::execution::{Executing as _, Value, Values, Vm};

use std::path::Path;

/// the kind of the file at `path`, from its extension; else error 102
pub fn kind_of(path: &Path) -> Result<FileKind, Errors> {
    FileKind::of(&SourceId::File(path.to_path_buf()))
        .ok_or_else(|| error::unknown_extension(path).into())
}

/// the kind and the text of the file at `path`; not read without a kind
/// (102), else error 101 if it cannot be read: each error given to `fail`,
/// then `Sandbox` and no text (the tool does not run)
pub fn load<F>(path: &Path, fail: F) -> (FileKind, String)
where
    F: FnMut(Error),
{
    let loaded = kind_of(path).and_then(|kind| {
        let content = std::fs::read_to_string(path).map_err(|_| error::read_file(path))?;
        Ok((kind, content))
    });
    loaded.unwrap_or_else(|errs| {
        errs.into_iter().for_each(fail);
        (FileKind::Sandbox, String::new())
    })
}

/// a text that went through every pass
pub struct Compiled {
    pub tir: tir::Module,
    /// the value of each `Eval`, by its id
    pub values: Values,
}

/// the passes after the type checking on `tir`, without error: its `lir`
/// generated, then executed by `vm`, which keeps its globals
pub fn evaluate(tir: tir::Module, vm: &mut Vm) -> Compiled {
    let values = tir.generate().execute(vm);
    Compiled { tir, values }
}

/// what the user asked for, in command order, at its place
pub enum CommandOutput<'a> {
    /// a definition: nothing to show
    Defined,
    /// the value of an `Eval`
    Value(&'a Value, Span),
    Type(&'a tir::Type, Span),
    /// the definition asked for, at the span of its name in the `Help`
    HelpExpr(tir::ExprHelp<'a, tir::Module>, Span),
    HelpType(tir::TypeHelp<'a, tir::Module>, Span),
}

/// outputs of the commands of `compiled`, in order; a `Help` is of a
/// definition of the module (`compiled` is a file alone)
pub fn outputs(compiled: &Compiled) -> impl Iterator<Item = CommandOutput<'_>> {
    let tir = &compiled.tir;
    tir.commands().iter().map(move |cmd| match cmd {
        tir::Command::DefineExpr(_) | tir::Command::DefineType(_) => CommandOutput::Defined,
        tir::Command::Eval(id) => {
            CommandOutput::Value(compiled.values.get(*id), tir[*id].body().span())
        }
        tir::Command::TypeOf(id) => CommandOutput::Type(tir[*id].ty(), tir[*id].body().span()),
        tir::Command::HelpExpr(var) => CommandOutput::HelpExpr(
            tir::ExprHelp {
                def: &tir[var.value],
                names: tir,
            },
            var.span,
        ),
        tir::Command::HelpType(var) => CommandOutput::HelpType(
            tir::TypeHelp {
                def: &tir[var.value],
                names: tir,
            },
            var.span,
        ),
    })
}
