use crate::kir::{Names, Node, PrettyIn, Scope, TypeId, reference};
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

/// a type: built by `builtin`, `variable` or `error` only, so a use is always of a
/// definition of its scope
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type(TypeKind);

/// what a `Type` is, to match on
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    Builtin(Node<BuiltinType>),
    /// use of a type definition, resolved by the resolution
    Variable(Node<TypeId>),
    /// what the resolution could not build, at its span: its error is
    /// reported, the passes after it do not report it again
    Error(Span),
}

impl Type {
    /// the built-in type `builtin`
    pub fn builtin(builtin: Node<BuiltinType>) -> Self {
        Type(TypeKind::Builtin(builtin))
    }

    /// a use of the type definition `var`; panics if `scope` does not have
    /// it (a bug of the caller: ids are made by `kir`)
    pub fn variable<S>(scope: &S, var: Node<TypeId>) -> Self
    where
        S: Scope<TypeId>,
    {
        assert!(scope.has(var.value), "a type of the scope");
        Type(TypeKind::Variable(var))
    }

    /// what could not be built at `span`, its error reported
    pub fn error(span: Span) -> Self {
        Type(TypeKind::Error(span))
    }

    /// what it is
    pub fn kind(&self) -> &TypeKind {
        &self.0
    }
}

impl PrettyIn for Type {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        match self.kind() {
            TypeKind::Builtin(builtin) => builtin.value.pretty(theme),
            TypeKind::Variable(var) => theme.ty_var(&reference(names, var.value)),
            TypeKind::Error(_) => Doc::text("<error>"),
        }
    }
}

impl Spanned for Type {
    fn span(&self) -> Span {
        match self.kind() {
            TypeKind::Builtin(builtin) => builtin.span(),
            TypeKind::Variable(var) => var.span(),
            TypeKind::Error(span) => *span,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::{In, Module, ModuleId, TypeStore};
    use crate::location::SourceId;

    /// a scope of one type definition
    struct Only(TypeId);

    impl Scope<TypeId> for Only {
        fn has(&self, id: TypeId) -> bool {
            id == self.0
        }
    }

    fn node<T>(value: T, start: usize, end: usize) -> Node<T> {
        Node {
            value,
            span: Span::new(start, end),
        }
    }

    /// a module defining the type `N`
    fn module() -> (Module, TypeId) {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let n = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 8));
        module.define_type(n, Type::builtin(node(BuiltinType::Nat, 5, 8)));
        module.define();
        (module, n)
    }

    #[test]
    fn a_builtin_as_written() {
        let (module, _) = module();
        let nat = Type::builtin(node(BuiltinType::Nat, 3, 6));
        let shown = In {
            value: &nat,
            names: &module,
        };
        assert_eq!(shown.make_string(&Theme::default()), "nat");
        assert_eq!(nat.span(), Span::new(3, 6));
    }

    #[test]
    fn a_variable_with_the_name_of_its_definition() {
        let (module, n) = module();
        assert_eq!(n.to_string(), "0.0");
        let var = Type::variable(&Only(n), node(n, 10, 11));
        assert_eq!(var.kind(), &TypeKind::Variable(node(n, 10, 11)));
        let shown = In {
            value: &var,
            names: &module,
        };
        assert_eq!(shown.make_string(&Theme::default()), "N@0.0");
        assert_eq!(var.span(), Span::new(10, 11));
    }

    #[test]
    fn an_error_at_its_span() {
        let (module, _) = module();
        let error = Type::error(Span::new(2, 5));
        assert_eq!(error.kind(), &TypeKind::Error(Span::new(2, 5)));
        assert_eq!(error.span(), Span::new(2, 5));
        let shown = In {
            value: &error,
            names: &module,
        };
        assert_eq!(shown.make_string(&Theme::default()), "<error>");
    }

    #[test]
    #[should_panic(expected = "a type of the scope")]
    fn a_variable_outside_its_scope() {
        let (_, n) = module();
        let mut module = Module::new(ModuleId(1), SourceId::File("m2".into()));
        let m = module.declare_type(node("M".to_string(), 0, 1), Span::new(0, 1));
        Type::variable(&Only(n), node(m, 0, 1));
    }
}
