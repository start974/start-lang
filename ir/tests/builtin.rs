//! `BuiltinType`

use ir::builtin::{Integer, Signed, Type as BuiltinType, Unsigned};
use num_bigint::BigInt;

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
    let number = |s: &str| s.parse::<num_bigint::BigUint>().unwrap();
    assert!(Unsigned::U8.holds(&number("255")));
    assert!(!Unsigned::U8.holds(&number("256")));
    assert!(Unsigned::U128.holds(&number("340282366920938463463374607431768211455")));
    assert!(!Unsigned::U128.holds(&number("340282366920938463463374607431768211456")));
    assert_eq!(Unsigned::U16.size(), 2);
    assert_eq!(Unsigned::Usize.size(), size_of::<usize>());
}

#[test]
fn signed_type_names() {
    let names = Signed::ALL.map(|s| BuiltinType::from(s).source_name());
    assert_eq!(names, ["i8", "i16", "i32", "i64", "i128", "isize"]);
}

#[test]
fn signed_min_and_max() {
    assert_eq!((Signed::I8.min(), Signed::I8.max()), (-128, 127));
    assert_eq!(Signed::I64.max(), i128::from(i64::MAX));
    assert_eq!(
        (Signed::I128.min(), Signed::I128.max()),
        (i128::MIN, i128::MAX)
    );
    assert_eq!(Signed::Isize.max(), isize::MAX as i128);
    assert_eq!(Signed::I16.size(), 2);
}

#[test]
fn signed_holds_a_number_between_its_bounds() {
    let number = |s: &str| s.parse::<BigInt>().unwrap();
    assert!(Signed::I8.holds(&number("127")));
    assert!(Signed::I8.holds(&number("-128")));
    assert!(!Signed::I8.holds(&number("128")));
    assert!(!Signed::I8.holds(&number("-129")));
    assert!(Signed::I128.holds(&number("170141183460469231731687303715884105727")));
    assert!(!Signed::I128.holds(&number("170141183460469231731687303715884105728")));
}

#[test]
fn integer_holds_a_number_signed_or_not() {
    let number = |s: &str| s.parse::<BigInt>().unwrap();
    assert!(Integer::from(Unsigned::U8).holds(&number("255")));
    assert!(!Integer::from(Unsigned::U8).holds(&number("256")));
    assert!(!Integer::from(Unsigned::U8).holds(&number("-1")));
    assert!(Integer::from(Signed::I8).holds(&number("-1")));
    assert_eq!(Integer::ALL.len(), 12);
    assert_eq!(
        BuiltinType::from(Integer::from(Signed::I32)).source_name(),
        "i32"
    );
}
