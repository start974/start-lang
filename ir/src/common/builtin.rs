use pp::pretty::*;

// ============================================================================
// Builtin Type
// ============================================================================

/// type known by the compiler, a keyword: `nat`, `bool`, `char`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinType {
    /// natural numbers
    Nat,
    /// booleans
    Bool,
    /// characters
    Char,
}

impl BuiltinType {
    /// name as written in the source
    pub fn source_name(self) -> &'static str {
        match self {
            BuiltinType::Nat => "nat",
            BuiltinType::Bool => "bool",
            BuiltinType::Char => "char",
        }
    }
}

/// printed as written in the source
impl Pretty for BuiltinType {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        theme.ty_var(&self.source_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_type_names() {
        let theme = Theme::default();
        assert_eq!(BuiltinType::Nat.make_string(&theme), "nat");
        assert_eq!(BuiltinType::Bool.make_string(&theme), "bool");
        assert_eq!(BuiltinType::Char.make_string(&theme), "char");
    }
}
