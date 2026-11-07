use crate::location::{Span, Spanned};
#[allow(deprecated)]
use crate::tir::DefId;
use crate::tir::{DefInfo, Expression, ExpressionDefinition};
use pp::pretty::*;

// ============================================================================
// Command Kind
// ============================================================================

/// typed command; type definitions leave no command
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandKind {
    ExpressionDefinition(Box<ExpressionDefinition>),
    Eval(Expression),
    TypeOf(Expression),
    Help(Help),
}

// ============================================================================
// Command
// ============================================================================

/// typed command; no span: what was written is in `pir`, the spans in its
/// nodes
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub kind: CommandKind,
}

/// the command, as `kir` prints it (debug output)
impl Pretty for Command {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        let (keyword, doc) = match &self.kind {
            CommandKind::ExpressionDefinition(def) => ("Definition", def.pretty(theme)),
            CommandKind::Eval(expr) => ("Eval", expr.pretty(theme)),
            CommandKind::TypeOf(expr) => ("TypeOf", expr.pretty(theme)),
            CommandKind::Help(help) => ("Help", theme.expr_var(&help.def.id)),
        };
        theme
            .keyword(&keyword)
            .append(Doc::space())
            .append(doc)
            .append(theme.operator(&"."))
            .group()
    }
}

// ============================================================================
// Help
// ============================================================================

/// answer of `Help`: the definition asked for, at the span of the name asked
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Help {
    pub def: DefInfo,
    pub span: Span,
}

impl Spanned for Help {
    fn span(&self) -> Span {
        self.span
    }
}

#[allow(deprecated)]
impl Pretty for Help {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        let def = &self.def;
        let doc_ty = match (def.id.id, &def.ty) {
            (DefId::Expr(_), ty) => Doc::nil()
                .append(theme.operator(&":"))
                .append(Doc::softline())
                .append(ty.pretty(theme).group()),
            (DefId::Type(_), ty) => Doc::nil()
                .append(theme.operator(&":="))
                .append(Doc::softline())
                .append(ty.pretty(theme).group()),
        };
        let documentation = match &def.doc {
            Some(doc) => Doc::hardline().append(doc.pretty(theme)).nest(2),
            None => Doc::nil(),
        };
        theme
            .expr_var(&def.id.name)
            .append(Doc::space())
            .append(doc_ty)
            .append(documentation)
    }
}
