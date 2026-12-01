use crate::location::Spanned;
use crate::printer::DocBuilder;
use crate::sir::Node;
use crate::sir::printer::{Ann, Builder as _, Pretty};
use pretty::RcDoc;

// ============================================================================
// Pattern
// ============================================================================
#[derive(Debug, Clone, PartialEq, Eq, Spanned)]
pub enum Pattern {
    /// the name defined
    Variable(Node<String>),
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Pattern
where
    Builder: DocBuilder<Ann>,
{
    type Ann = Ann;

    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Pattern::Variable(var) => Builder::definition_variable(var.value.as_str()),
        }
    }
}
