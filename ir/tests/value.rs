//! `Value`, `Values`: what the `vm` gives back, and its printing

use ir::kir::{self, ExprStore as _};
use ir::lir::Constant;
use ir::location::SourceId;
use ir::printer::DocBuilder;
use ir::value::printer::{Ann, Printer};
use ir::value::{Value, Values};
use std::fmt;

/// no look, the digits by groups of 3, an exponent as Rust writes it
struct Grouped;

impl Printer for Grouped {
    fn width(&self) -> usize {
        80
    }

    fn write(&self, _: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }
}

impl DocBuilder for Grouped {
    type Annot = Ann;

    fn aux(&self) -> &() {
        &()
    }

    fn grouping(&self) -> usize {
        3
    }

    fn positive_exponent(&self) -> usize {
        16
    }

    fn negative_exponent(&self) -> usize {
        3
    }
}

/// `value`, printed as a constant
fn shown(value: Value) -> String {
    Grouped.string_of(&value)
}

#[test]
fn printed_as_constants() {
    assert_eq!(shown(Value::U32(1234567)), "1_234_567");
    assert_eq!(shown(Value::U8(123)), "123");
    assert_eq!(shown(Value::I8(-123)), "-123");
    assert_eq!(shown(Value::I64(-1234567)), "-1_234_567");
    assert_eq!(shown(Value::Bool(true)), "true");
    assert_eq!(shown(Value::Char('\n')), "'\\n'");
}

#[test]
fn a_floating_point_number_has_a_point_always() {
    assert_eq!(shown(Value::F32(1.5)), "1.5");
    assert_eq!(shown(Value::F64(1000.0)), "1_000.0");
    assert_eq!(shown(Value::F64(1234567.25)), "1_234_567.25");
    // an exponent from 10^16 and below 10^-4 (the `{:?}` of Rust)
    assert_eq!(shown(Value::F64(1e30)), "1.0e30");
    assert_eq!(shown(Value::F32(1.5e-7)), "1.5e-7");
}

#[test]
fn a_value_is_made_from_a_constant() {
    assert_eq!(Value::from(&Constant::U8(3)), Value::U8(3));
    assert_eq!(Value::from(&Constant::F64(2.5)), Value::F64(2.5));
    assert_eq!(Value::from(&Constant::Character('c')), Value::Char('c'));
    assert_eq!(
        Value::from(&Constant::I128(Box::new(-1))),
        Value::I128(Box::new(-1))
    );
}

#[test]
fn the_value_of_each_eval_by_its_id() {
    let mut module = kir::Module::new(kir::ModuleId(0), SourceId::Tui(0));
    let ids: Vec<_> = (0..2)
        .map(|_| module.declare_expr(kir::Name::fresh()))
        .collect();
    let values: Values = [(ids[0], Value::U8(1)), (ids[1], Value::Bool(false))]
        .into_iter()
        .collect();
    assert_eq!(values.get(ids[0]), &Value::U8(1));
    assert_eq!(values.get(ids[1]), &Value::Bool(false));
}

#[test]
#[should_panic(expected = "a value per #eval")]
fn a_value_for_an_eval_that_is_not_there_panics() {
    let mut module = kir::Module::new(kir::ModuleId(0), SourceId::Tui(0));
    let id = module.declare_expr(kir::Name::fresh());
    Values::default().get(id);
}

#[test]
fn integers_of_many_digits_by_groups_of_3() {
    let max = |n: u128| shown(Value::U128(Box::new(n)));
    assert_eq!(
        max(u128::MAX),
        "340_282_366_920_938_463_463_374_607_431_768_211_455"
    );
    assert_eq!(shown(Value::U64(u64::MAX)), "18_446_744_073_709_551_615");
    assert_eq!(
        shown(Value::I128(Box::new(i128::MIN))),
        "-170_141_183_460_469_231_731_687_303_715_884_105_728"
    );
    assert_eq!(shown(Value::Usize(100)), "100");
    assert_eq!(shown(Value::U32(1000)), "1_000");
}

#[test]
fn floating_point_numbers_of_many_digits() {
    // every digit that tells the number from its neighbours, no more
    assert_eq!(shown(Value::F64(std::f64::consts::PI)), "3.141592653589793");
    assert_eq!(shown(Value::F32(std::f32::consts::PI)), "3.1415927");
    assert_eq!(
        shown(Value::F64(123_456_789.123_456_79)),
        "123_456_789.12345679"
    );
    // the largest and the smallest of each type
    assert_eq!(shown(Value::F32(f32::MAX)), "3.4028235e38");
    assert_eq!(shown(Value::F64(f64::MAX)), "1.7976931348623157e308");
    assert_eq!(shown(Value::F32(f32::EPSILON)), "1.1920929e-7");
    assert_eq!(
        shown(Value::F64(f64::MIN_POSITIVE)),
        "2.2250738585072014e-308"
    );
    // the last integer part written in full, then the exponent
    assert_eq!(
        shown(Value::F64(9_007_199_254_740_992.0)),
        "9_007_199_254_740_992.0"
    );
    assert_eq!(shown(Value::F64(1.0e16)), "1.0e16");
    assert_eq!(
        shown(Value::F64(12_345_678_901_234_567_890.0)),
        "1.2345678901234567e19"
    );
    // the smallest written in full, then the exponent
    assert_eq!(shown(Value::F64(0.0001)), "0.0001");
    assert_eq!(shown(Value::F64(0.000_012_345_678_9)), "1.23456789e-5");
}

#[test]
fn every_integer_constant_is_a_value() {
    use ir::builtin::Integer;
    use num_bigint::BigInt;
    for ty in Integer::ALL {
        let constant = Constant::number(&BigInt::from(1), ty).expect("1 fits every type");
        assert_eq!(shown(Value::from(&constant)), "1", "{}", ty.source_name());
    }
    assert_eq!(Value::from(&Constant::F32(1.5)), Value::F32(1.5));
    assert_eq!(Value::from(&Constant::Bool(true)), Value::Bool(true));
}
