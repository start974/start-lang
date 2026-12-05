//! The module: its globals, then its entry.

use super::global::global;
use ir::{lir, tir};
use std::collections::HashSet;

// ============================================================================
// Module
// ============================================================================

/// the globals, then the entry, of the module
pub(in crate::codegen) fn generate(module: &tir::Module) -> lir::Module {
    let defined: HashSet<_> = ids(module, defined_expr).collect();
    // the order of the ids: topological (the resolution)
    let globals = (module.exprs().iter())
        .filter(|def| defined.contains(&def.id()) && Some(def.id()) != module.main())
        .map(global)
        .collect();
    lir::Module {
        globals,
        entry: entry(module),
    }
}

/// the `main` of a file of code, else the value of each `Eval`, in command order
fn entry(module: &tir::Module) -> lir::Entry {
    let output = |id: lir::ExprId| lir::Output {
        id,
        expr: super::expression::expression(module[id].body()),
    };
    match module.main() {
        Some(id) => lir::Entry::Main(output(id)),
        None => lir::Entry::Evals(ids(module, evaluated).map(output).collect()),
    }
}

// ============================================================================
// Commands
// ============================================================================

/// the ids `pick` takes from the commands of the module, in order
fn ids(
    module: &tir::Module,
    pick: fn(&tir::Command) -> Option<lir::ExprId>,
) -> impl Iterator<Item = lir::ExprId> {
    module.commands().iter().filter_map(pick)
}

/// the expression a command defines
fn defined_expr(command: &tir::Command) -> Option<lir::ExprId> {
    if let tir::Command::DefineExpr(id) = command {
        Some(*id)
    } else {
        None
    }
}

/// the expression a command evaluates
fn evaluated(command: &tir::Command) -> Option<lir::ExprId> {
    if let tir::Command::Eval(id) = command {
        Some(*id)
    } else {
        None
    }
}
