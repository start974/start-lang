use crate::kir::{Command, CommandKind, DefInfo, DefRef, ModuleId, Pattern};
use pp::pretty::*;
use std::collections::BTreeMap;

// ============================================================================
// Module
// ============================================================================

/// a module (a file, or an input of the TUI): its commands in source
/// order, with the tables of its definitions
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub id: ModuleId,
    pub commands: Vec<Command>,
    /// the definitions of the module, with their documentation
    pub defs: BTreeMap<DefRef, DefInfo>,
}

/// the commands, each definition after its documentation
impl Pretty for Module {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        Doc::intersperse(
            self.commands.iter().map(|cmd| {
                let doc = match &cmd.kind {
                    CommandKind::ExpressionDefinition(def) => {
                        let Pattern::Variable(var) = &def.pattern;
                        self.defs[&var.value.id.into()].doc.as_ref()
                    }
                    CommandKind::TypeDefinition(def) => self.defs[&def.id.into()].doc.as_ref(),
                    _ => None,
                };
                match doc {
                    Some(doc) => theme
                        .documentation(&"(**")
                        .append(Doc::space())
                        .append(doc.pretty(theme))
                        .append(Doc::space())
                        .append(theme.documentation(&"*)"))
                        .append(Doc::hardline()),
                    None => Doc::nil(),
                }
                .append(cmd.pretty(theme))
            }),
            Doc::hardline(),
        )
    }
}
