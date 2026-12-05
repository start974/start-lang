//! A sandbox: its commands (a definition, `#eval`, `#check`, `#help`) in source order.

use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::sir::{Definition, Query};
use pretty::RcDoc;

// ============================================================================
// Command
// ============================================================================

/// what a sandbox runs: a query or a definition
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Query(Query),
    Definition(Definition),
}

impl From<Query> for Command {
    fn from(query: Query) -> Command {
        Command::Query(query)
    }
}

impl From<Definition> for Command {
    fn from(def: Definition) -> Command {
        Command::Definition(def)
    }
}

// ============================================================================
// Sandbox
// ============================================================================

/// what a `.snbx` or an input of the TUI holds: definitions and commands, in
/// source order
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sandbox {
    pub commands: Vec<Command>,
}

// ============================================================================
// Printing
// ============================================================================

/// an item: its keyword and its content
impl<Builder> Pretty<Builder> for Command
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        match self {
            Command::Query(query) => query.pretty(b),
            Command::Definition(def) => def.pretty(b),
        }
    }
}

/// its commands, one per line
impl<Builder> Pretty<Builder> for Sandbox
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        RcDoc::intersperse(
            self.commands.iter().map(|cmd| cmd.pretty(b)),
            Builder::hardline(),
        )
    }
}
