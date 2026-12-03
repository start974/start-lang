//! `lir`: the printing of a module, its constants

use ir::kir::{self, ExprStore as _, ModuleId, Name};
use ir::lir::printer::{PLAIN, Plain, Pretty, Printer as _};
use ir::lir::{Constant, Entry, Expression, Global, Module, Output};
use ir::location::SourceId;

fn printed<P>(x: &P) -> String
where
    P: Pretty<Plain>,
{
    PLAIN.string_of(x)
}

#[test]
fn a_constant_of_each_type() {
    assert_eq!(printed(&Constant::U8(42)), "42");
    assert_eq!(printed(&Constant::I8(-42)), "-42");
    assert_eq!(
        printed(&Constant::I128(Box::new(i128::MIN))),
        i128::MIN.to_string()
    );
    assert_eq!(printed(&Constant::Bool(true)), "true");
    assert_eq!(printed(&Constant::Character('c')), "'c'");
    assert_eq!(printed(&Constant::Character('\'')), "'\\''");
}

#[test]
fn definitions_then_main() {
    let mut ids = kir::Module::new(ModuleId(0), SourceId::Tui(1));
    let a = ids.declare_expr("a".to_string());
    let eval = ids.declare_expr(Name::fresh());
    let module = Module {
        globals: vec![Global {
            id: a,
            symbol: "a".to_string(),
            init: Expression::Constant(Constant::U8(3)),
        }],
        entry: Entry::Evals(vec![Output {
            id: eval,
            expr: Expression::Global(a),
        }]),
    };
    assert_eq!(
        printed(&module),
        "(* --- definitions --- *)\nglobal #0.0 (* a *) := 3\n\n\
         (* --- evals --- *)\neval #0.1 := #0.0"
    );
}

#[test]
fn a_global_of_a_previous_module_and_an_empty_main() {
    let mut previous = kir::Module::new(ModuleId(0), SourceId::Tui(1));
    let a = previous.declare_expr("a".to_string());
    let mut ids = kir::Module::new(ModuleId(1), SourceId::Tui(2));
    let b = ids.declare_expr("b".to_string());
    let module = Module {
        globals: vec![Global {
            id: b,
            symbol: "b".to_string(),
            init: Expression::Global(a),
        }],
        entry: Entry::Evals(Vec::new()),
    };
    assert_eq!(
        printed(&module),
        "(* --- definitions --- *)\nglobal #1.0 (* b *) := #0.0\n\n(* --- evals --- *)"
    );
}

#[test]
fn a_constant_is_the_one_of_tir() {
    let constant: ir::tir::Constant = Constant::U16(7);
    assert_eq!(constant.ty(), ir::builtin::Unsigned::U16.into());
}
