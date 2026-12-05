//! The formatting of the definitions and of `main`: each keyword kept as a command's.

use super::token::command_keyword;
use crate::formatting::Formatting;
use ir::pir::definition::TypedBy;
use ir::pir::{Definition, ExpressionDefinition, Main, MainDefinition, TypeDefinition};

// ============================================================================
// Main
// ============================================================================

impl Formatting for Main {
    fn format(self) -> Self {
        Main {
            keyword: command_keyword(self.keyword),
            def: Box::new(self.def.format()),
        }
    }
}

impl Formatting for MainDefinition {
    fn format(self) -> Self {
        MainDefinition {
            colon: self.colon.format(),
            ty: self.ty.format(),
            eq_def: self.eq_def.format(),
            body: self.body.format(),
        }
    }
}

// ============================================================================
// Definition
// ============================================================================

impl Formatting for Definition {
    fn format(self) -> Self {
        match self {
            Definition::Expression {
                keyword,
                definition,
            } => Definition::Expression {
                keyword: command_keyword(keyword),
                definition: Box::new(definition.format()),
            },
            Definition::Type {
                keyword,
                definition,
            } => Definition::Type {
                keyword: command_keyword(keyword),
                definition: Box::new(definition.format()),
            },
        }
    }
}

// ============================================================================
// Expression definition
// ============================================================================

impl Formatting for ExpressionDefinition {
    fn format(self) -> Self {
        ExpressionDefinition {
            pattern: self.pattern.format(),
            typed_by: self.typed_by.map(Formatting::format),
            eq_def: self.eq_def.format(),
            body: self.body.format(),
        }
    }
}

impl Formatting for TypedBy {
    fn format(self) -> Self {
        TypedBy {
            colon: self.colon.format(),
            ty: self.ty.format(),
        }
    }
}

// ============================================================================
// Type definition
// ============================================================================

impl Formatting for TypeDefinition {
    fn format(self) -> Self {
        TypeDefinition {
            name: self.name.format(),
            eq_def: self.eq_def.format(),
            ty: self.ty.format(),
        }
    }
}
