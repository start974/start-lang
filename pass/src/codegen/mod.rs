//! `tir` → `lir`: the code to answer the `Eval`s of a module. Each defined
//! expression becomes a global, named by its id, in the order of the ids
//! (topological: the resolution);
//! each `Eval` a value of `main`, in command order. Types and
//! spans are dropped. No state: a global of a previous module (an input of
//! the TUI) is named by its id too. No error: `tir` has none.

use ir::tir::Named as _;
use ir::{lir, tir};
use std::collections::HashSet;

/// `tir` → `lir`: `tir.generate()`
pub trait Generating {
    /// the code of the typed module: its globals, then its `main`
    fn generate(&self) -> lir::Module;
}

impl Generating for tir::Module {
    fn generate(&self) -> lir::Module {
        let defined: HashSet<_> = (self.commands().iter())
            .filter_map(|cmd| match cmd {
                tir::Command::DefineExpr(id) => Some(*id),
                _ => None,
            })
            .collect();
        // the order of the ids: topological (the resolution)
        let globals = (self.exprs().iter())
            .filter(|def| defined.contains(&def.id()))
            .map(global)
            .collect();
        let main = (self.commands().iter())
            .filter_map(|cmd| match cmd {
                tir::Command::Eval(id) => Some(lir::Output {
                    id: *id,
                    expr: expression(self[*id].body()),
                }),
                _ => None,
            })
            .collect();
        lir::Module { globals, main }
    }
}

/// the constant, its type erased
fn constant(constant: &tir::Constant) -> lir::Constant {
    match constant {
        tir::Constant::Number(n) => lir::Constant::Nat(n.value.clone()),
        tir::Constant::Bool(b) => lir::Constant::Bool(b.value),
        tir::Constant::Character(c) => lir::Constant::Char(c.value),
    }
}

/// the expression: a use is of the global named by its id
fn expression(expr: &tir::Expression) -> lir::Expression {
    match expr {
        tir::Expression::Constant(c) => lir::Expression::Constant(constant(c)),
        tir::Expression::Variable(var, _) => lir::Expression::Global(var.value),
    }
}

/// the definition, a global
fn global(def: &tir::ExprDef) -> lir::Global {
    lir::Global {
        id: def.id(),
        symbol: def.name().to_string(),
        init: expression(def.body()),
    }
}
