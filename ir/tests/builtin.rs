//! `BuiltinType`

use ir::builtin::{BuiltinType, Unsigned};

#[test]
fn builtin_type_names() {
    assert_eq!(BuiltinType::Bool.source_name(), "bool");
    assert_eq!(BuiltinType::Char.source_name(), "char");
}

#[test]
fn unsigned_type_names() {
    use Unsigned::{U8, U16, U32, U64, U128, Usize};
    let names = [U8, U16, U32, U64, U128, Usize].map(|u| BuiltinType::from(u).source_name());
    assert_eq!(names, ["u8", "u16", "u32", "u64", "u128", "usize"]);
}

#[test]
fn unsigned_max() {
    assert_eq!(Unsigned::U8.max(), 255);
    assert_eq!(Unsigned::U16.max(), 65_535);
    assert_eq!(Unsigned::U64.max(), u128::from(u64::MAX));
    assert_eq!(Unsigned::U128.max(), u128::MAX);
    assert_eq!(Unsigned::Usize.max(), usize::MAX as u128);
}

#[test]
fn smallest_unsigned_holding_a_number() {
    let smallest = |s: &str| Unsigned::smallest(&s.parse().unwrap());
    assert_eq!(smallest("255"), Some(Unsigned::U8));
    assert_eq!(smallest("256"), Some(Unsigned::U16));
    assert_eq!(smallest("4294967296"), Some(Unsigned::U64));
    assert_eq!(
        smallest("340282366920938463463374607431768211455"),
        Some(Unsigned::U128)
    );
    assert_eq!(smallest("340282366920938463463374607431768211456"), None);
}

#[test]
fn unsigned_holds_a_number_of_its_bytes() {
    let number = |s: &str| s.parse::<bignum::BUint>().unwrap();
    assert_eq!(number("0").size(), 0);
    assert_eq!(number("255").size(), 1);
    assert_eq!(number("256").size(), 2);
    assert!(Unsigned::U8.holds(&number("255")));
    assert!(!Unsigned::U8.holds(&number("256")));
    assert!(Unsigned::U128.holds(&number("340282366920938463463374607431768211455")));
    assert!(!Unsigned::U128.holds(&number("340282366920938463463374607431768211456")));
    assert_eq!(Unsigned::U16.size(), 2);
    assert_eq!(Unsigned::Usize.size(), size_of::<usize>());
}
