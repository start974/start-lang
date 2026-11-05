use crate::location::SourceId;
use crate::sir::{Command, CommandKind, Documentation};
use pp::pretty::*;

// ============================================================================
// File
// ============================================================================

/// commands of a file, in source order, and its module documentation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// where the file comes from
    pub source: SourceId,
    /// the first `(** … *)` of the file, followed by a blank line
    pub module_doc: Option<Documentation>,
    pub commands: Vec<Command>,
}

/// `(** doc *)` on its own line
fn pretty_doc<'a>(doc: &'a Documentation, theme: &Theme) -> Doc<'a> {
    theme
        .documentation(&"(**")
        .append(Doc::space())
        .append(doc.pretty(theme))
        .append(Doc::space())
        .append(theme.documentation(&"*)"))
        .append(Doc::hardline())
}

/// the module documentation and a blank line, then the commands, each
/// definition after its documentation
impl Pretty for File {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        let module_doc = match &self.module_doc {
            Some(doc) => pretty_doc(doc, theme).append(Doc::hardline()),
            None => Doc::nil(),
        };
        module_doc.append(Doc::intersperse(
            self.commands.iter().map(|cmd| {
                let doc = match &cmd.kind {
                    CommandKind::ExpressionDefinition(def) => def.doc.as_ref(),
                    CommandKind::TypeDefinition(def) => def.doc.as_ref(),
                    _ => None,
                };
                doc.map_or(Doc::nil(), |doc| pretty_doc(doc, theme))
                    .append(cmd.pretty(theme))
            }),
            Doc::hardline(),
        ))
    }
}
