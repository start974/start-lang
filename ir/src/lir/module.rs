use crate::lir::Global;
use pp::pretty::*;

// ============================================================================
// Module
// ============================================================================

/// code of a module: its definitions, a global each, with its type; the vm
/// defines them in order, then evaluates the commands from them
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Module {
    pub globals: Vec<Global>,
}

impl Pretty for Module {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        Doc::intersperse(
            self.globals.iter().map(|global| global.pretty(theme)),
            Doc::hardline(),
        )
    }
}
