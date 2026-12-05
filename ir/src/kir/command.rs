//! The commands of a module, as written in the source: what they check, evaluate or ask.

use crate::kir::printer::Pretty;
use crate::kir::{ExprId, Names, Node, Scope, TypeId, reference};
use crate::printer::{
    AnnotateComment, AnnotateDefinitionVariable, AnnotateExpressionVariable, AnnotateKeyword,
    AnnotateTypeVariable, DocBuilder,
};
use crate::sir;
use crate::sir::printer::{PLAIN as SIR_PLAIN, Printer as _};
use pretty::RcDoc;

// ============================================================================
// Command Kind
// ============================================================================

/// what a `Command` is, to match on
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandKind {
    /// the place of the type definition in the order of the commands; the
    /// definition itself is in the `Module`
    DefineType(TypeId),
    /// the place of the expression definition, as `DefineType`
    DefineExpr(ExprId),
    /// the expression to evaluate: a definition of the module, of a fresh
    /// name
    Eval(ExprId),
    /// the expression to type, as `Eval`
    TypeOf(ExprId),
    /// the type definition asked for
    HelpType(Node<TypeId>),
    /// the expression definition asked for
    HelpExpr(Node<ExprId>),
    /// a command the resolution could not build, as lowered: its error is
    /// reported, the passes after it skip it; boxed, rare and larger than
    /// the others
    LeftOut(Box<sir::Command>),
}

// ============================================================================
// Command
// ============================================================================

/// command: built by `eval`, `type_of`, `help_type` or `help_expr`, a
/// `define_type` or `define_expr`, each one checked against its scope (for a
/// define, the module: its own definitions); a definition not placed, an
/// intermediate one, is not shown. No span: what
/// was written is in `pir`, the spans in its nodes
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command(CommandKind);

impl Command {
    /// the place of the type definition `id`; panics if `scope` (the
    /// module) does not have it (a bug of the caller: ids are made by `kir`)
    pub fn define_type<S>(scope: &S, id: TypeId) -> Self
    where
        S: Scope<TypeId>,
    {
        assert!(scope.has(id), "a type of the scope");
        Command(CommandKind::DefineType(id))
    }

    /// the place of the expression definition `id`; panics as `define_type`
    pub fn define_expr<S>(scope: &S, id: ExprId) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(id), "an expression of the scope");
        Command(CommandKind::DefineExpr(id))
    }

    /// `eval` of the expression definition `id`; panics as `define_type`
    pub fn eval<S>(scope: &S, id: ExprId) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(id), "an expression of the scope");
        Command(CommandKind::Eval(id))
    }

    /// `typeof` of the expression definition `id`; panics as `define_type`
    pub fn type_of<S>(scope: &S, id: ExprId) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(id), "an expression of the scope");
        Command(CommandKind::TypeOf(id))
    }

    /// `help var`, of a type definition; panics if `scope` does not have it
    /// (a bug of the caller: ids are made by `kir`)
    pub fn help_type<S>(scope: &S, var: Node<TypeId>) -> Self
    where
        S: Scope<TypeId>,
    {
        assert!(scope.has(var.value), "a type of the scope");
        Command(CommandKind::HelpType(var))
    }

    /// `help var`, of an expression definition; panics as `help_type`
    pub fn help_expr<S>(scope: &S, var: Node<ExprId>) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(var.value), "an expression of the scope");
        Command(CommandKind::HelpExpr(var))
    }

    /// `cmd`, left out: its error reported
    pub fn left_out(cmd: sir::Command) -> Self {
        Command(CommandKind::LeftOut(Box::new(cmd)))
    }

    /// what it is
    pub fn kind(&self) -> &CommandKind {
        &self.0
    }
}

// ============================================================================
// Printing
// ============================================================================

/// a definition by its id; a command left out `(* left out *)`, then its
/// `sir`
impl<'n, Program, Builder> Pretty<Builder, &'n Program> for Command
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let names = *b.aux();
        match self.kind() {
            CommandKind::DefineType(id) => {
                let name = reference(names, *id);
                RcDoc::text("define")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_type_variable())
                    .group()
            }
            CommandKind::DefineExpr(id) => {
                let name = reference(names, *id);
                RcDoc::text("define")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_definition_variable())
                    .group()
            }
            CommandKind::Eval(id) => {
                let name = reference(names, *id);
                RcDoc::text("eval")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_expression_variable())
                    .group()
            }
            CommandKind::TypeOf(id) => {
                let name = reference(names, *id);
                RcDoc::text("typeof")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_expression_variable())
                    .group()
            }
            CommandKind::HelpType(var) => {
                let name = reference(names, var.value);
                RcDoc::text("help type")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_type_variable())
                    .group()
            }
            CommandKind::HelpExpr(var) => {
                let name = reference(names, var.value);
                RcDoc::text("help expr")
                    .annotate_keyword()
                    .append(Builder::space())
                    .append(RcDoc::text(name).annotate_expression_variable())
                    .group()
            }
            // shortcut: its `sir` without look, a document of another IR;
            // annotated as a whole once a theme can render both
            CommandKind::LeftOut(cmd) => RcDoc::text("(* left out *)")
                .annotate_comment()
                .append(Builder::space())
                .append(RcDoc::text(SIR_PLAIN.string_of(cmd.as_ref()))),
        }
    }
}
