use super::{Expression, ExpressionDefinition, ExpressionName, TypeDefinition};
use crate::location::{Span, Spanned};
use crate::pir::printer::Pretty;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateOperator, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::token::Symbol;
use crate::token::Token;
use pretty::RcDoc;

// ============================================================================
// Keyword
// ============================================================================
#[derive(Debug)]
pub struct Definition;

#[derive(Debug)]
pub struct Type;

#[derive(Debug)]
pub struct Eval;

#[derive(Debug)]
pub struct Check;

#[derive(Debug)]
pub struct Help;

// ============================================================================
// Command
// ============================================================================

#[derive(Debug)]
pub enum Command {
    ExpressionDefinition {
        keyword: Token<Definition>,
        def: Box<ExpressionDefinition>,
    },
    TypeDefinition {
        keyword: Token<Type>,
        def: Box<TypeDefinition>,
    },
    Eval {
        keyword: Token<Eval>,
        expr: Box<Expression>,
    },
    TypeOf {
        keyword: Token<Check>,
        expr: Box<Expression>,
    },
    Help {
        keyword: Token<Help>,
        var: Box<Token<ExpressionName>>,
    },
}

impl Spanned for Command {
    fn span(&self) -> Span {
        let span_keyword = match self {
            Command::ExpressionDefinition { keyword, .. } => keyword.span(),
            Command::TypeDefinition { keyword, .. } => keyword.span(),
            Command::Eval { keyword, .. } => keyword.span(),
            Command::TypeOf { keyword, .. } => keyword.span(),
            Command::Help { keyword, .. } => keyword.span(),
        };
        let span_content = match self {
            Command::ExpressionDefinition { def, .. } => def.span(),
            Command::TypeDefinition { def, .. } => def.span(),
            Command::Eval { expr, .. } => expr.span(),
            Command::TypeOf { expr, .. } => expr.span(),
            Command::Help { var, .. } => var.span(),
        };
        span_keyword + span_content
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Definition
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text("def").annotate_keyword()
    }
}

impl<Builder> Pretty<Builder> for Type
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text("type").annotate_keyword()
    }
}

impl<Builder> Pretty<Builder> for Eval
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(Symbol::Eval.to_string()).annotate_keyword()
    }
}

impl<Builder> Pretty<Builder> for Check
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(Symbol::Check.to_string()).annotate_keyword()
    }
}

impl<Builder> Pretty<Builder> for Help
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(Symbol::Help.to_string()).annotate_keyword()
    }
}

impl<Builder> Pretty<Builder> for Command
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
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
            Command::ExpressionDefinition { keyword, def } => keyword
                .pretty(b)
                .append(Builder::softline())
                .append(def.pretty(b).nest(2))
                .group(),
            Command::TypeDefinition { keyword, def } => keyword
                .pretty(b)
                .append(Builder::softline())
                .append(def.pretty(b).nest(2))
                .group(),
            Command::Eval { keyword, expr } => keyword
                .pretty(b)
                .append(Builder::softline())
                .append(expr.pretty(b).nest(2))
                .group(),
            Command::TypeOf { keyword, expr } => keyword
                .pretty(b)
                .append(Builder::softline())
                .append(expr.pretty(b).nest(2))
                .group(),
            Command::Help { keyword, var } => keyword
                .pretty(b)
                .append(Builder::softline())
                .append(var.pretty(b).nest(2))
                .group(),
        }
    }
}
