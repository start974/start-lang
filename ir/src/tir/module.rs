use crate::tir::{Command, ModuleId};
use pp::pretty::*;

// ============================================================================
// Module
// ============================================================================

/// a typed module (a file, or an input of the TUI): its commands in source
/// order
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub id: ModuleId,
    pub commands: Vec<Command>,
}

impl Pretty for Module {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        Doc::intersperse(
            self.commands.iter().map(|cmd| cmd.pretty(theme)),
            Doc::hardline(),
        )
    }
}
