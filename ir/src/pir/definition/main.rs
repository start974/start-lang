//! The definition of `main` (`main_definition`): its type token and its body; and
//! the `main` that gives it (`Main`).

use crate::builtin::Type as BuiltinType;
use crate::location::{Span, Spanned};
use crate::pir;
use crate::pir::definition::EqDef;
use crate::pir::expression::Colon;
use crate::printer::{Annotation, DocBuilder, Pretty};
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// Main Definition
// ============================================================================

/// `: u8 := body`, what follows `main`: no name (the keyword is it), the
/// type is the one token `u8`
#[derive(Debug)]
pub struct MainDefinition {
    pub colon: Token<Colon>,
    pub ty: Token<BuiltinType>,
    pub eq_def: Token<EqDef>,
    pub body: pir::Expression,
}

impl Spanned for MainDefinition {
    fn span(&self) -> Span {
        self.colon.span() + self.body.span()
    }
}

// ============================================================================
// Keyword
// ============================================================================

/// the keyword `main`
#[derive(Debug)]
pub struct Keyword;

// ============================================================================
// Main
// ============================================================================

/// `main : u8 := body`
#[derive(Debug)]
pub struct Main {
    pub keyword: Token<Keyword>,
    pub def: Box<MainDefinition>,
}

impl Spanned for Main {
    fn span(&self) -> Span {
        self.keyword.span() + self.def.span()
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for MainDefinition
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        self.colon
            .pretty(b)
            .append(Builder::softline())
            .append(self.ty.pretty(b))
            .append(Builder::space())
            .append(self.eq_def.pretty(b))
            .append(Builder::softline().append(self.body.pretty(b).group()))
    }
}

impl<Builder> Pretty<Builder> for Keyword
where
    Builder: DocBuilder,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Annotation> {
        RcDoc::text("main").annotate(Annotation::Keyword)
    }
}

impl<Builder> Pretty<Builder> for Main
where
    Builder: DocBuilder,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Annotation> {
        // the comments before the keyword are out of the group: the break after them is a line break
        self.keyword.pretty_leading(b).append(
            self.keyword
                .value
                .pretty(b)
                .append(self.keyword.pretty_trailing(b))
                .append(Builder::space())
                .append(self.def.pretty(b).nest(2))
                .group(),
        )
    }
}
