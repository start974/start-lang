use crate::lir::{ExprId, Expression};
use pp::pretty::*;

// ============================================================================
// Global
// ============================================================================

/// global value: `global #id symbol := init`, its value computed once
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Global {
    /// the id of its definition in `tir`
    pub id: ExprId,
    /// name for debugging (`a`), never used to find the global
    pub symbol: String,
    pub init: Expression,
}

impl Pretty for Global {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        Doc::nil()
            .append(theme.keyword(&"global"))
            .append(Doc::space())
            .append(theme.def_var(&format!("#{}", self.id)))
            .append(Doc::space())
            .append(theme.comment(&self.symbol))
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(Doc::line().append(self.init.pretty(theme)).nest(2))
            .group()
    }
}
