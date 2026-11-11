use crate::common::BuiltinType;
use crate::kir::Node;
use crate::location::{Span, Spanned};
use num_bigint::BigUint;
use pp::pretty::*;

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

impl Pretty for Constant {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        match self {
            Constant::Bool(b) => theme.boolean(b.value),
            Constant::Number(n) => theme.number(&n.value),
            Constant::Character(c) => theme.character(c.value),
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
    use pp::StreamColored;

    fn colored(doc: Doc<'_>) -> String {
        let mut text = String::new();
        doc.render_raw(80, &mut StreamColored::new(&mut text))
            .expect("writing to a String cannot fail");
        text
    }

    fn node<T>(value: T) -> Node<T> {
        Node {
            value,
            span: Span::default(),
        }
    }

    #[test]
    fn type_and_printing() {
        let theme = Theme::colored();
        let constants = [
            (Constant::Number(node(3u8.into())), BuiltinType::Nat),
            (Constant::Bool(node(true)), BuiltinType::Bool),
            (Constant::Character(node('c')), BuiltinType::Char),
        ];
        let types: Vec<_> = constants.iter().map(|(c, _)| c.ty()).collect();
        let expected: Vec<_> = constants.iter().map(|(_, ty)| *ty).collect();
        assert_eq!(types, expected);
        assert_eq!(
            constants[1].0.make_string(&theme),
            colored(theme.boolean(true))
        );
    }
}
