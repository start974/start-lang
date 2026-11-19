use crate::execution::Value;
use ir::lir::{ExprId, Expression};
use std::collections::HashMap;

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
            Expression::Constant(c) => Value::from(c),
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

/// the values of the `main` of a module: the value of each `Eval`, by its id
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Values(HashMap<ExprId, Value>);

impl Values {
    /// the value of the `Eval` `id`; panics if the module has no such `Eval`
    pub fn get(&self, id: ExprId) -> &Value {
        self.0.get(&id).expect("a value per #eval")
    }
}

impl FromIterator<(ExprId, Value)> for Values {
    fn from_iter<I: IntoIterator<Item = (ExprId, Value)>>(iter: I) -> Self {
        Values(iter.into_iter().collect())
    }
}
