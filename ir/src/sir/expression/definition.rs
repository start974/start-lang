use crate::printer::DocBuilder;
use crate::sir::printer::{Ann, Pretty, operator};
use crate::sir::{Documentation, Expression, Pattern, Type};
use pretty::RcDoc;

// ============================================================================
// Expression Definition
// ============================================================================

/// `pattern : ty := body`, with the documentation written before it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionDefinition {
    pub doc: Option<Documentation>,
    pub pattern: Pattern,
    pub ty: Option<Type>,
    pub body: Expression,
}

// ============================================================================
// Printing
// ============================================================================

/// `pattern : T := body`
impl<Builder> Pretty<Builder> for ExpressionDefinition
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        let ty = match &self.ty {
            Some(ty) => Builder::line()
                .append(operator(":"))
                .append(Builder::space())
                .append(ty.pretty(b))
                .nest(4)
                .group(),
            None => Builder::nil(),
        };
        self.pattern
            .pretty(b)
            .append(ty)
            .append(Builder::space())
            .append(operator(":="))
            .append(Builder::line().append(self.body.pretty(b).group()).nest(2))
    }
}
