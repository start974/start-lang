//! The `Vm`: the values of the globals, and the evaluation of an expression.

use ir::lir::{ExprId, Expression};
use ir::value::Value;
use std::collections::HashMap;

// ============================================================================
// Vm
// ============================================================================

/// runs the modules one after the other: the values of the globals of the
/// previous modules (the inputs of the TUI) are kept, by the id of their
/// definition
#[derive(Debug, Default, Clone)]
pub struct Vm {
    globals: HashMap<ExprId, Value>,
}

impl Vm {
    /// the value of `expr`; panics on a global not defined yet: the globals
    /// of a `lir` come after the ones they use
    pub fn eval(&self, expr: &Expression) -> Value {
        match expr {
            Expression::Literal(c) => Value::from(c),
            Expression::Global(id) => {
                (self.globals.get(id).cloned()).expect("a global defined before its use")
            }
        }
    }

    /// the global `id` defined by the value of `init`
    pub fn define(&mut self, id: ExprId, init: &Expression) {
        let value = self.eval(init);
        self.globals.insert(id, value);
    }
}
