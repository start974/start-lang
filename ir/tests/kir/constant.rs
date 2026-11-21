//! `Constant`: its type, its printing

use ir::builtin::{BuiltinType, Unsigned};
use ir::kir::printer::{Plain, Printer as _};
use ir::kir::{Constant, Node};
use ir::location::Span;

fn node<T>(value: T) -> Node<T> {
    Node {
        value,
        span: Span::default(),
    }
}

#[test]
fn type_and_printing() {
    let constants = [
        (
            Constant::Number(node(3u8.into())),
            BuiltinType::Unsigned(Unsigned::U8),
        ),
        (Constant::Bool(node(true)), BuiltinType::Bool),
        (Constant::Character(node('c')), BuiltinType::Char),
    ];
    let types: Vec<_> = constants.iter().map(|(c, _)| c.ty()).collect();
    let expected: Vec<_> = constants.iter().map(|(_, ty)| *ty).collect();
    assert_eq!(types, expected);
    let printed: Vec<_> = constants.iter().map(|(c, _)| Plain.string_of(c)).collect();
    assert_eq!(printed, ["3", "true", "'c'"]);
}
