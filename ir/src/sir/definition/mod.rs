//! The definitions of `sir`: one module and one type for each kind.

pub mod expression;
pub mod main;
pub mod ty;

pub use expression::Expression;
pub use main::Main;
pub use ty::Type;

use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::sir::printer::Pretty;
use pretty::RcDoc;

// ============================================================================
// Definition
// ============================================================================

/// a definition: of an expression or of a type
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Definition {
    Expression(Box<Expression>),
    Type(Box<Type>),
}

impl From<Expression> for Definition {
    fn from(def: Expression) -> Definition {
        Definition::Expression(Box::new(def))
    }
}

impl From<Type> for Definition {
    fn from(def: Type) -> Definition {
        Definition::Type(Box::new(def))
    }
}

// ============================================================================
// Printing
// ============================================================================

/// an item: its documentation before it, then its keyword and its content
impl<Builder> Pretty<Builder> for Definition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Definition::Expression(def) => def
                .doc
                .as_ref()
                .map(|doc| doc.pretty(b).append(Builder::hardline()))
                .unwrap_or_else(Builder::nil)
                .append(
                    RcDoc::text("def")
                        .annotate_keyword()
                        .append(Builder::space())
                        .append(def.pretty(b))
                        .group(),
                ),
            Definition::Type(def) => def
                .doc
                .as_ref()
                .map(|doc| doc.pretty(b).append(Builder::hardline()))
                .unwrap_or_else(Builder::nil)
                .append(
                    RcDoc::text("type")
                        .annotate_keyword()
                        .append(Builder::space())
                        .append(def.pretty(b))
                        .group(),
                ),
        }
    }
}
