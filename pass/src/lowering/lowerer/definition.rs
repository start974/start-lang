//! `Lowering` of the definitions and of `main`, with the documentation before their keyword.

use super::expression::pattern;
use super::ty::ty;
use crate::lowering::{Error, Lowering};
use diagnostic::Partial;
use ir::location::Spanned;
use ir::sir::Node;
use ir::token::{Token, Trivia};
use ir::{pir, sir};

// ============================================================================
// Main
// ============================================================================

/// `main : u8 := e`: its keyword's span, its type and its body, with the documentation
/// before the keyword; the parser only gives `u8`, the type checking will check it
impl Lowering for pir::Main {
    type Output = sir::definition::Main;

    fn lower(&self) -> Partial<sir::definition::Main, Error> {
        let doc = documentation(&self.keyword);
        let span = self.keyword.span();
        let ty = sir::Type::Builtin((&self.def.ty).into());
        self.def.body.lower().map(|body| sir::definition::Main {
            doc,
            span,
            ty,
            body,
        })
    }
}

// ============================================================================
// Definition
// ============================================================================

/// a `def` or a `type`, its documentation the one before its keyword
impl Lowering for pir::Definition {
    type Output = sir::Definition;

    fn lower(&self) -> Partial<sir::Definition, Error> {
        match self {
            pir::Definition::Expression {
                keyword,
                definition,
            } => {
                let doc = documentation(keyword);
                let pattern = pattern(&definition.pattern);
                let ty = (definition.typed_by.as_ref()).map(|typed_by| ty(&typed_by.ty));
                definition.body.lower().map(|body| {
                    sir::definition::Expression {
                        doc,
                        pattern,
                        ty,
                        body,
                    }
                    .into()
                })
            }
            pir::Definition::Type {
                keyword,
                definition,
            } => {
                let doc = documentation(keyword);
                let name = Node::from(&definition.name).map(String::from);
                let ty = ty(&definition.ty);
                Partial::ok(sir::definition::Type { doc, name, ty }.into())
            }
        }
    }
}

// ============================================================================
// Documentation
// ============================================================================

/// documentation comment written just before a keyword
fn documentation<T>(keyword: &Token<T>) -> Option<sir::Documentation> {
    match keyword.leading().last() {
        Some(Trivia::DocComment(doc_comment)) => Some(doc_comment.lower().get()),
        _ => None,
    }
}
