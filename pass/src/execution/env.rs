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
        self.0.get(&id).expect("a value per Eval")
    }
}

impl FromIterator<(ExprId, Value)> for Values {
    fn from_iter<I: IntoIterator<Item = (ExprId, Value)>>(iter: I) -> Self {
        Values(iter.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Executing as _;
    use ir::kir::{self, ExprStore as _};
    use ir::lir::{Constant, Global, Module, Output};
    use ir::location::{SourceId, Span};

    /// `n` ids of expressions of the module `module`: the ids are made by
    /// `kir` only
    fn ids(module: usize, n: usize) -> Vec<ExprId> {
        let mut m = kir::Module::new(kir::ModuleId(module), SourceId::Tui(module));
        (0..n)
            .map(|_| m.declare_expr(kir::Name::Fresh, Span::default()))
            .collect()
    }

    fn global(id: ExprId, init: Expression) -> Global {
        Global {
            id,
            symbol: format!("g{id}"),
            init,
        }
    }

    fn nat(n: u8) -> Value {
        Value::Nat(n.into())
    }

    #[test]
    fn the_globals_in_order_then_main() {
        let ids = ids(0, 3);
        let (a, b, e) = (ids[0], ids[1], ids[2]);
        let module = Module {
            globals: vec![
                global(a, Expression::Constant(Constant::Nat(3u8.into()))),
                global(b, Expression::Global(a)),
            ],
            main: vec![Output {
                id: e,
                expr: Expression::Global(b),
            }],
        };
        let mut vm = Vm::default();
        let values = module.execute(&mut vm);
        assert_eq!(values.get(e), &nat(3));
        // the globals kept, not `main`
        assert_eq!(vm.eval(&Expression::Global(b)), nat(3));
        assert_eq!(
            vm.eval(&Expression::Constant(Constant::Char('x'))),
            Value::Char('x')
        );
    }

    #[test]
    fn a_global_of_a_previous_module() {
        let (first, second) = (ids(0, 1), ids(1, 1));
        let mut vm = Vm::default();
        let previous = Module {
            globals: vec![global(first[0], Expression::Constant(Constant::Bool(true)))],
            main: vec![],
        };
        previous.execute(&mut vm);
        let next = Module {
            globals: vec![],
            main: vec![Output {
                id: second[0],
                expr: Expression::Global(first[0]),
            }],
        };
        assert_eq!(next.execute(&mut vm).get(second[0]), &Value::Bool(true));
    }

    #[test]
    #[should_panic(expected = "a global defined before its use")]
    fn a_global_used_before_its_definition() {
        let ids = ids(0, 1);
        Vm::default().eval(&Expression::Global(ids[0]));
    }
}
