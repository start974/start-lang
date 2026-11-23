//! `Constant`: its type, its printing

use ir::builtin::{BuiltinType, Unsigned};
use ir::kir::Constant;
use ir::kir::printer::{Plain, Printer as _};

#[test]
fn type_and_printing() {
    let constants = [
        (
            Constant::Number(3u8.into()),
            BuiltinType::Unsigned(Unsigned::U8),
        ),
        (Constant::Bool(true), BuiltinType::Bool),
        (Constant::Character('c'), BuiltinType::Char),
    ];
    let types: Vec<_> = constants.iter().map(|(c, _)| c.ty().unwrap()).collect();
    let expected: Vec<_> = constants.iter().map(|(_, ty)| *ty).collect();
    assert_eq!(types, expected);
    let above = Constant::Number("340282366920938463463374607431768211456".parse().unwrap());
    assert_eq!(above.ty(), None);
    let printed: Vec<_> = constants.iter().map(|(c, _)| Plain.string_of(c)).collect();
    assert_eq!(printed, ["3", "true", "'c'"]);
}
