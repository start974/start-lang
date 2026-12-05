//! The names of `pir`: of a definition, of an expression, of a type.

use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateDefinitionVariable, AnnotateExpressionVariable, AnnotateTypeVariable, DocBuilder,
};
use pretty::RcDoc;
use std::borrow::Cow;
use std::ops::Deref;

// ============================================================================
// Names
// ============================================================================

/// the name a definition defines: `a` in `def a := …`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionName(pub String);

/// its name, to take it out
impl From<DefinitionName> for String {
    fn from(name: DefinitionName) -> String {
        name.0
    }
}

/// its text, for a document (`RcDoc::text(&name)`)
impl<'a> From<&'a DefinitionName> for Cow<'a, str> {
    fn from(name: &'a DefinitionName) -> Cow<'a, str> {
        Cow::Borrowed(&name.0)
    }
}

impl Deref for DefinitionName {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

/// a use of a name in an expression, the argument of `#help`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpressionName(pub String);

/// its name, to take it out
impl From<ExpressionName> for String {
    fn from(name: ExpressionName) -> String {
        name.0
    }
}

/// its text, for a document (`RcDoc::text(&name)`)
impl<'a> From<&'a ExpressionName> for Cow<'a, str> {
    fn from(name: &'a ExpressionName) -> Cow<'a, str> {
        Cow::Borrowed(&name.0)
    }
}

impl Deref for ExpressionName {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

/// a type name: defined and used
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeName(pub String);

/// its name, to take it out
impl From<TypeName> for String {
    fn from(name: TypeName) -> String {
        name.0
    }
}

/// its text, for a document (`RcDoc::text(&name)`)
impl<'a> From<&'a TypeName> for Cow<'a, str> {
    fn from(name: &'a TypeName) -> Cow<'a, str> {
        Cow::Borrowed(&name.0)
    }
}

impl Deref for TypeName {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for DefinitionName
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateDefinitionVariable<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self).annotate_definition_variable()
    }
}

impl<Builder> Pretty<Builder> for ExpressionName
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateExpressionVariable<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self).annotate_expression_variable()
    }
}

impl<Builder> Pretty<Builder> for TypeName
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self).annotate_type_variable()
    }
}
