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
