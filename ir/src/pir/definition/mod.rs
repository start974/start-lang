//! The definitions of `pir` (`definition`): `def` and `type`, each its keyword
//! and what it defines (`expression_definition`, `type_definition`), and the
//! one of `main` (`main_definition`).

use crate::location::{Span, Spanned};
use crate::pir::printer::{Pretty, keyworded};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::token::{Token, Trivia};
use pretty::RcDoc;

pub mod expression;
pub mod main;
pub mod ty;

pub use expression::{EqDef, ExpressionDefinition, TypedBy};
pub use main::{Main, MainDefinition};
pub use ty::TypeDefinition;

// ============================================================================
// Definition
// ============================================================================

/// a definition: `def` and the definition of an expression, or `type` and the definition of a type
#[derive(Debug)]
pub enum Definition {
    /// `def name : ty := body`
    Expression {
        keyword: Token<expression::Keyword>,
        definition: Box<ExpressionDefinition>,
    },
    /// `type Name := ty`
    Type {
        keyword: Token<ty::Keyword>,
        definition: Box<TypeDefinition>,
    },
}

impl Spanned for Definition {
    fn span(&self) -> Span {
        match self {
            Definition::Expression {
                keyword,
                definition,
            } => keyword.span() + definition.span(),
            Definition::Type {
                keyword,
                definition,
            } => keyword.span() + definition.span(),
        }
    }
}

impl Definition {
    /// the trivia before its keyword
    pub fn leading(&self) -> &[Trivia] {
        match self {
            Definition::Expression { keyword, .. } => keyword.leading(),
            Definition::Type { keyword, .. } => keyword.leading(),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Definition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            Definition::Expression {
                keyword,
                definition,
            } => keyworded(keyword, definition.pretty(b), b),
            Definition::Type {
                keyword,
                definition,
            } => keyworded(keyword, definition.pretty(b), b),
        }
    }
}
