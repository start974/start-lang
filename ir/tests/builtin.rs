//! `BuiltinType`

use ir::kir::ty::BuiltinType;

#[test]
fn builtin_type_names() {
    assert_eq!(BuiltinType::Nat.source_name(), "nat");
    assert_eq!(BuiltinType::Bool.source_name(), "bool");
    assert_eq!(BuiltinType::Char.source_name(), "char");
}
