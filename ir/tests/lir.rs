//! `lir`: the printing of a module, its constants

use ir::builtin::UInt;
use ir::kir::{self, ExprStore as _, ModuleId, Name};
use ir::lir::printer::{Plain, Pretty, Printer as _};
use ir::lir::{Constant, Expression, Global, Module, Output};
use ir::location::SourceId;

fn printed<P>(x: &P) -> String
where
    P: Pretty,
{
    Plain.string_of(x)
}

#[test]
fn a_constant_of_each_type() {
    assert_eq!(printed(&Constant::U8(42)), "42");
    assert_eq!(printed(&Constant::Bool(true)), "true");
    assert_eq!(printed(&Constant::Char('c')), "'c'");
    assert_eq!(printed(&Constant::Char('\'')), "'\\''");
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
        main: vec![Output {
            id: eval,
            expr: Expression::Global(a),
        }],
    };
    assert_eq!(
        printed(&module),
        "(* --- definitions --- *)\nglobal #0.0 (* a *) := 3\n\n\
         (* --- main --- *)\neval #0.1 := #0.0"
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
        main: Vec::new(),
    };
    assert_eq!(
        printed(&module),
        "(* --- definitions --- *)\nglobal #1.0 (* b *) := #0.0\n\n(* --- main --- *)"
    );
}

#[test]
fn a_constant_from_a_value() {
    assert_eq!(Constant::from(7u16), Constant::U16(7));
    assert_eq!(Constant::from(7usize), Constant::Usize(7));
    assert_eq!(Constant::from(7u128), Constant::U128(Box::new(7)));
    assert_eq!(Constant::from(true), Constant::Bool(true));
    assert_eq!(Constant::from('c'), Constant::Char('c'));
}

#[test]
fn a_constant_from_a_number_keeps_its_type() {
    assert_eq!(Constant::from(UInt::from(42u32)), Constant::U8(42));
    assert_eq!(Constant::from(UInt::from(300u32)), Constant::U16(300));
    assert_eq!(
        Constant::from(UInt::from(u128::MAX)),
        Constant::from(u128::MAX)
    );
}

#[test]
fn a_constant_takes_16_bytes() {
    assert_eq!(std::mem::size_of::<Constant>(), 16);
}
