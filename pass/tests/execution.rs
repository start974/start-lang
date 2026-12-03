//! `Executing`: the values of a `lir::Module`, in a `Vm` that keeps its
//! globals

use ir::kir::{self, ExprStore as _};
use ir::lir::{Constant, Entry, Global, Module, Output};
use ir::lir::{ExprId, Expression};
use ir::location::SourceId;
use ir::value::Value;
use pass::execution::{Executing as _, Vm};

/// `n` ids of expressions of the module `module`: the ids are made by
/// `kir` only
fn ids(module: usize, n: usize) -> Vec<ExprId> {
    let mut m = kir::Module::new(kir::ModuleId(module), SourceId::Tui(module));
    (0..n).map(|_| m.declare_expr(kir::Name::fresh())).collect()
}

fn global(id: ExprId, init: Expression) -> Global {
    Global {
        id,
        symbol: format!("g{id}"),
        init,
    }
}

fn unsigned(n: u8) -> Value {
    Value::U8(n)
}

#[test]
fn the_globals_in_order_then_main() {
    let ids = ids(0, 3);
    let (a, b, e) = (ids[0], ids[1], ids[2]);
    let module = Module {
        globals: vec![
            global(a, Expression::Constant(Constant::U8(3))),
            global(b, Expression::Global(a)),
        ],
        entry: Entry::Evals(vec![Output {
            id: e,
            expr: Expression::Global(b),
        }]),
    };
    let mut vm = Vm::default();
    let values = module.execute(&mut vm);
    assert_eq!(values.get(e), &unsigned(3));
    // the globals kept, not `main`
    assert_eq!(vm.eval(&Expression::Global(b)), unsigned(3));
    assert_eq!(
        vm.eval(&Expression::Constant(Constant::Character('x'))),
        Value::Char('x')
    );
}

#[test]
fn a_global_of_a_previous_module() {
    let (first, second) = (ids(0, 1), ids(1, 1));
    let mut vm = Vm::default();
    let previous = Module {
        globals: vec![global(first[0], Expression::Constant(Constant::Bool(true)))],
        entry: Entry::Evals(vec![]),
    };
    previous.execute(&mut vm);
    let next = Module {
        globals: vec![],
        entry: Entry::Evals(vec![Output {
            id: second[0],
            expr: Expression::Global(first[0]),
        }]),
    };
    assert_eq!(next.execute(&mut vm).get(second[0]), &Value::Bool(true));
}

#[test]
#[should_panic(expected = "a global defined before its use")]
fn a_global_used_before_its_definition() {
    let ids = ids(0, 1);
    Vm::default().eval(&Expression::Global(ids[0]));
}

#[test]
fn a_signed_constant_is_a_signed_value() {
    let ids = ids(0, 2);
    let module = Module {
        globals: vec![global(ids[0], Expression::Constant(Constant::I8(-5)))],
        entry: Entry::Evals(vec![Output {
            id: ids[1],
            expr: Expression::Global(ids[0]),
        }]),
    };
    assert_eq!(
        module.execute(&mut Vm::default()).get(ids[1]),
        &Value::I8(-5)
    );
    let vm = Vm::default();
    for (c, v) in [
        (Constant::I16(-1), Value::I16(-1)),
        (Constant::I32(-1), Value::I32(-1)),
        (Constant::I64(-1), Value::I64(-1)),
        (
            Constant::I128(Box::new(i128::MIN)),
            Value::I128(Box::new(i128::MIN)),
        ),
        (Constant::Isize(-1), Value::Isize(-1)),
    ] {
        assert_eq!(vm.eval(&Expression::Constant(c)), v);
    }
}

#[test]
fn a_floating_point_constant_is_a_floating_point_value() {
    let ids = ids(0, 2);
    let module = Module {
        globals: vec![global(ids[0], Expression::Constant(Constant::F32(1.5)))],
        entry: Entry::Evals(vec![Output {
            id: ids[1],
            expr: Expression::Global(ids[0]),
        }]),
    };
    assert_eq!(
        module.execute(&mut Vm::default()).get(ids[1]),
        &Value::F32(1.5)
    );
    assert_eq!(
        Vm::default().eval(&Expression::Constant(Constant::F64(-2.5))),
        Value::F64(-2.5)
    );
}
