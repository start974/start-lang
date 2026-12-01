use super::{Expression, ExpressionDefinition, TypeDefinition, Variable};
use crate::location::{Span, Spanned};
use crate::pir::printer::{Ann, Pretty, keyword, name, node};
use crate::printer::DocBuilder;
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
        var: Box<Variable>,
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
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        keyword("def")
    }
}

impl<Builder> Pretty<Builder> for Type
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        keyword("type")
    }
}

impl<Builder> Pretty<Builder> for Eval
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        keyword(Symbol::Eval.to_string())
    }
}

impl<Builder> Pretty<Builder> for Check
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        keyword(Symbol::Check.to_string())
    }
}

impl<Builder> Pretty<Builder> for Help
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        keyword(Symbol::Help.to_string())
    }
}

impl<Builder> Pretty<Builder> for Command
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Command::ExpressionDefinition { keyword, def } => node(b, keyword)
                .append(Builder::softline())
                .append(def.pretty(b).nest(2))
                .group(),
            Command::TypeDefinition { keyword, def } => node(b, keyword)
                .append(Builder::softline())
                .append(def.pretty(b).nest(2))
                .group(),
            Command::Eval { keyword, expr } => node(b, keyword)
                .append(Builder::softline())
                .append(expr.pretty(b).nest(2))
                .group(),
            Command::TypeOf { keyword, expr } => node(b, keyword)
                .append(Builder::softline())
                .append(expr.pretty(b).nest(2))
                .group(),
            Command::Help { keyword, var } => node(b, keyword)
                .append(Builder::softline())
                .append(name(var, Ann::ExpressionVariable).nest(2))
                .group(),
        }
    }
}
