//! `Constant`: its type, its printing

use bigdecimal::BigDecimal;
use ir::builtin::{Float, Integer, Signed, Type as BuiltinType, Unsigned};
use ir::kir::Constant;
use ir::kir::printer::{PLAIN, Printer as _};
use num_bigint::BigInt;

#[test]
fn type_and_printing() {
    let constants = [
        Constant::from(BigInt::from(3u8)),
        Constant::U32(3),
        Constant::I8(-3),
        Constant::Bool(true),
        Constant::Character('c'),
    ];
    // the type of a number without suffix is found by the inference
    let types: Vec<_> = constants.iter().map(Constant::ty).collect();
    assert_eq!(
        types,
        [
            None,
            Some(BuiltinType::Integer(Integer::Unsigned(Unsigned::U32))),
            Some(BuiltinType::Integer(Integer::Signed(Signed::I8))),
            Some(BuiltinType::Bool),
            Some(BuiltinType::Char)
        ]
    );
    let printed: Vec<_> = constants.iter().map(|c| PLAIN.string_of(c)).collect();
    assert_eq!(printed, ["3", "3u32", "-3i8", "true", "'c'"]);
}

#[test]
fn an_integer_of_a_type_holds_what_fits() {
    assert_eq!(
        Constant::unsigned(&255u8.into(), Unsigned::U8),
        Some(Constant::U8(255))
    );
    assert_eq!(
        Constant::signed(&BigInt::from(-128), Signed::I8),
        Some(Constant::I8(-128))
    );
}

#[test]
fn a_number_that_does_not_fit_its_type_has_none() {
    assert_eq!(Constant::unsigned(&256u16.into(), Unsigned::U8), None);
    assert_eq!(Constant::signed(&BigInt::from(128), Signed::I8), None);
    assert_eq!(Constant::signed(&BigInt::from(-129), Signed::I8), None);
}

#[test]
fn a_number_without_type_can_be_negative() {
    let number = Constant::from(BigInt::from(-3));
    assert_eq!(number.ty(), None);
    assert_eq!(PLAIN.string_of(&number), "-3");
}

#[test]
fn a_number_in_a_signed_or_an_unsigned_type() {
    assert_eq!(
        Constant::number(&BigInt::from(-128), Integer::Signed(Signed::I8)),
        Some(Constant::I8(-128))
    );
    assert_eq!(
        Constant::number(&BigInt::from(255), Integer::Unsigned(Unsigned::U8)),
        Some(Constant::U8(255))
    );
    // it does not fit: no constant
    assert_eq!(
        Constant::number(&BigInt::from(128), Integer::Signed(Signed::I8)),
        None
    );
    assert_eq!(
        Constant::number(&BigInt::from(-1), Integer::Unsigned(Unsigned::U8)),
        None
    );
}

#[test]
fn a_decimal_without_type_has_none_and_is_printed_with_a_point() {
    for (value, shown) in [("1.5", "1.5"), ("1000", "1000.0"), ("1e30", "1.0e30")] {
        let decimal = Constant::from(value.parse::<BigDecimal>().unwrap());
        assert_eq!(decimal.ty(), None, "{value}");
        assert_eq!(PLAIN.string_of(&decimal), shown, "{value}");
    }
}

#[test]
fn a_decimal_in_a_floating_point_type_is_a_float() {
    let value: BigDecimal = "1.5".parse().unwrap();
    assert_eq!(
        Constant::decimal(&value, Float::F32),
        Some(Constant::F32(1.5))
    );
    assert_eq!(
        Constant::decimal(&value, Float::F64),
        Some(Constant::F64(1.5))
    );
    // the type, and the printing
    let f32 = Constant::F32(1.5);
    assert_eq!(f32.ty(), Some(BuiltinType::Float(Float::F32)));
    assert_eq!(PLAIN.string_of(&f32), "1.5f32");
    assert_eq!(PLAIN.string_of(&Constant::F64(2.0)), "2.0f64");
}

#[test]
fn a_decimal_is_rounded_once_to_its_type() {
    // the text is read by the type itself, not through an `f64`
    let value: BigDecimal = "1.1".parse().unwrap();
    assert_eq!(
        Constant::decimal(&value, Float::F32),
        Some(Constant::F32("1.1".parse::<f32>().unwrap()))
    );
}

#[test]
fn a_decimal_beyond_the_largest_of_its_type_has_none() {
    let big: BigDecimal = "1e39".parse().unwrap();
    assert_eq!(Constant::decimal(&big, Float::F32), None);
    assert!(Constant::decimal(&big, Float::F64).is_some());
    let huge: BigDecimal = "1e400".parse().unwrap();
    assert_eq!(Constant::decimal(&huge, Float::F64), None);
}

#[test]
fn every_integer_type_has_its_constant() {
    for ty in Integer::ALL {
        let constant = Constant::number(&BigInt::from(1), ty).expect("1 fits every type");
        assert_eq!(constant.ty(), Some(BuiltinType::Integer(ty)));
        assert_eq!(PLAIN.string_of(&constant), format!("1{}", ty.source_name()));
    }
}

#[test]
fn a_boolean_and_a_character_are_constants() {
    assert_eq!(Constant::from(true), Constant::Bool(true));
    assert_eq!(Constant::from('c'), Constant::Character('c'));
}
