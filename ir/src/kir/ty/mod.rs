use crate::kir::{Node, PrettyIn, Program, TypeId};
use crate::location::{Span, Spanned};
use pp::pretty::*;

pub mod definition;

// ============================================================================
// Builtin
// ============================================================================

pub use crate::common::BuiltinType;

// ============================================================================
// Type
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Builtin(Node<BuiltinType>),
    /// use of a type definition, resolved by the resolution
    Variable(Node<TypeId>),
}

impl PrettyIn for Type {
    fn pretty_in<'a>(&'a self, program: &'a Program, theme: &Theme) -> Doc<'a> {
        match self {
            Type::Builtin(builtin) => builtin.value.pretty(theme),
            Type::Variable(var) => theme.ty_var(&program.reference(var.value)),
        }
    }
}

impl Spanned for Type {
    fn span(&self) -> Span {
        match self {
            Type::Builtin(builtin) => builtin.span(),
            Type::Variable(var) => var.span(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::{In, Module};

    fn node<T>(value: T, start: usize, end: usize) -> Node<T> {
        Node {
            value,
            span: Span::new(start, end),
        }
    }

    /// a program with one module, defining the type `N`
    fn program() -> (Program, TypeId) {
        let mut program = Program::default();
        let mut module = Module::new(program.next_id(), "m");
        let n = module
            .define_type(node("N".to_string(), 0, 1), Span::new(0, 8))
            .with_ty(Type::Builtin(node(BuiltinType::Nat, 5, 8)))
            .id();
        program.add(module);
        (program, n)
    }

    #[test]
    fn a_builtin_as_written() {
        let (program, _) = program();
        let nat = Type::Builtin(node(BuiltinType::Nat, 3, 6));
        let shown = In {
            value: &nat,
            program: &program,
        };
        assert_eq!(shown.make_string(&Theme::default()), "nat");
        assert_eq!(nat.span(), Span::new(3, 6));
    }

    #[test]
    fn a_variable_with_the_name_of_its_definition() {
        let (program, n) = program();
        assert_eq!(n.to_string(), "0.0");
        let var = Type::Variable(node(n, 10, 11));
        let shown = In {
            value: &var,
            program: &program,
        };
        assert_eq!(shown.make_string(&Theme::default()), "N@0.0");
        assert_eq!(var.span(), Span::new(10, 11));
    }
}
