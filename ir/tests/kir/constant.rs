//! `Constant`: its type, its printing

use ir::builtin::{Integer, Signed, Type as BuiltinType, Unsigned};
use ir::kir::Constant;
use ir::kir::printer::{Plain, Printer as _};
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
    let printed: Vec<_> = constants.iter().map(|c| Plain.string_of(c)).collect();
    assert_eq!(printed, ["3", "3u32", "-3i8", "true", "'c'"]);
}

#[test]
fn an_integer_of_a_type_holds_what_fits() {
    assert_eq!(
        Constant::unsigned(&255u8.into(), Unsigned::U8),
        Constant::U8(255)
    );
    assert_eq!(
        Constant::signed(&BigInt::from(-128), Signed::I8),
        Constant::I8(-128)
    );
}

#[test]
#[should_panic]
fn a_number_that_does_not_fit_its_type_panics() {
    Constant::unsigned(&256u16.into(), Unsigned::U8);
}

#[test]
fn a_number_without_type_can_be_negative() {
    let number = Constant::from(BigInt::from(-3));
    assert_eq!(number.ty(), None);
    assert_eq!(Plain.string_of(&number), "-3");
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
