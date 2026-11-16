use crate::common::BuiltinType;
use crate::kir::Node;
use crate::location::{Span, Spanned};
use num_bigint::BigUint;

// ============================================================================
// Constant
// ============================================================================

/// constant, with its span; `tir` keeps it as it is
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    /// `true`, `false`
    Bool(Node<bool>),
    Number(Node<BigUint>),
    Character(Node<char>),
}

impl Constant {
    /// type of the constant
    pub fn ty(&self) -> BuiltinType {
        match self {
            Constant::Number(_) => BuiltinType::Nat,
            Constant::Bool(_) => BuiltinType::Bool,
            Constant::Character(_) => BuiltinType::Char,
        }
    }
}

impl Spanned for Constant {
    fn span(&self) -> Span {
        match self {
            Constant::Number(n) => n.span(),
            Constant::Character(c) => c.span(),
            Constant::Bool(b) => b.span(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::printer::{Plain, Printer as _};

    fn node<T>(value: T) -> Node<T> {
        Node {
            value,
            span: Span::default(),
        }
    }

    #[test]
    fn type_and_printing() {
        let constants = [
            (Constant::Number(node(3u8.into())), BuiltinType::Nat),
            (Constant::Bool(node(true)), BuiltinType::Bool),
            (Constant::Character(node('c')), BuiltinType::Char),
        ];
        let types: Vec<_> = constants.iter().map(|(c, _)| c.ty()).collect();
        let expected: Vec<_> = constants.iter().map(|(_, ty)| *ty).collect();
        assert_eq!(types, expected);
        assert_eq!(Plain.to_string(&constants[1].0), "true");
    }
}
