//! `Constant`: its type, its printing

use ir::builtin::{Type as BuiltinType, Unsigned};
use ir::kir::Constant;
use ir::kir::printer::{Plain, Printer as _};

#[test]
fn type_and_printing() {
    let constants = [
        Constant::Number(3u8.into(), None),
        Constant::Bool(true),
        Constant::Character('c'),
    ];
    // the type of a number without suffix is found by the inference
    let types: Vec<_> = constants.iter().map(Constant::ty).collect();
    assert_eq!(
        types,
        [None, Some(BuiltinType::Bool), Some(BuiltinType::Char)]
    );
    let printed: Vec<_> = constants.iter().map(|c| Plain.string_of(c)).collect();
    assert_eq!(printed, ["3", "true", "'c'"]);
}

#[test]
fn a_number_has_the_type_of_its_suffix() {
    let number = Constant::Number(3u8.into(), Some(Unsigned::U32));
    assert_eq!(number.ty(), Some(BuiltinType::Unsigned(Unsigned::U32)));
    assert_eq!(Plain.string_of(&number), "3u32");
}
