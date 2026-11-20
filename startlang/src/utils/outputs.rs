//! A text that went through every pass, and its outputs, for the tools that
//! run it (`run`, TUI, LSP); each tool builds its passes itself (the formatter
//! only lexes and parses).

use ir::location::{Span, Spanned};
use ir::tir::{self, Typed as _};
use pass::codegen::Generating as _;
use pass::execution::{Executing as _, Value, Values, Vm};

/// a text that went through every pass
pub struct Compiled {
    pub tir: tir::Module,
    /// the value of each `Eval`, by its id
    pub values: Values,
}

/// the passes after the type checking on `tir`, without error: its `lir`
/// generated, then executed by `vm`, which keeps its globals
pub fn evaluate(tir: tir::Module, vm: &mut Vm) -> Compiled {
    // codegen
    let lir = tir.generate();
    // execution
    let values = lir.execute(vm);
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
