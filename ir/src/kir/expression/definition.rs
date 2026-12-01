use crate::kir::printer::{Ann, Pretty, definition_variable, doc_of, keyword, operator};
use crate::kir::ty::definition::{help_doc, help_ty};
use crate::kir::{
    Documentation, Documented, Expression, ModuleId, Name, Named, Names, State, Type, reference,
};
use crate::location::{Span, Spanned};
use crate::printer::DocBuilder;
use pretty::RcDoc;
use std::fmt;

// ============================================================================
// Expression Identifier
// ============================================================================

/// identifier of an expression definition, given by the resolution: its
/// module (`parent`), and its index among the expression definitions of the
/// module (shown `parent.item`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExprId {
    pub(crate) parent: ModuleId,
    pub(crate) item: usize,
}

impl ExprId {
    /// the module of the definition
    pub fn parent(&self) -> ModuleId {
        self.parent
    }
}

impl fmt::Display for ExprId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.parent, self.item)
    }
}

// ============================================================================
// Expression Definition
// ============================================================================

/// `name [: ty] := body`
#[derive(Debug, Clone, PartialEq)]
pub struct ExprDef {
    id: ExprId,
    /// defined name, its span the one of the definition
    name: Name,
    /// empty when there is none
    doc: Documentation,
    /// the type written by the user (`a : T := …`)
    ty: Option<Type>,
    /// declared, then defined
    pub(in crate::kir) state: State<Expression>,
}

impl ExprDef {
    /// declared by its store (`ExprStore::declare_expr`), which gives its
    /// id: without documentation, type nor body
    pub(in crate::kir) fn new(id: ExprId, name: Name) -> Self {
        ExprDef {
            id,
            name,
            doc: Documentation::default(),
            ty: None,
            state: State::Declared,
        }
    }

    /// of the type `ty`, written by the user
    pub(in crate::kir) fn set_ty(&mut self, ty: Type) {
        self.ty = Some(ty);
    }

    /// its id
    pub fn id(&self) -> ExprId {
        self.id
    }

    /// its name, written or fresh
    pub fn name_node(&self) -> &Name {
        &self.name
    }

    /// the type written by the user
    pub fn ty(&self) -> Option<&Type> {
        self.ty.as_ref()
    }

    /// its body (`Expression::error` for one in error); panics if it is
    /// declared only
    pub fn body(&self) -> &Expression {
        self.state.get()
    }
}

impl Documented for ExprDef {
    fn doc(&self) -> &Documentation {
        &self.doc
    }

    fn set_doc(&mut self, doc: Documentation) {
        self.doc = doc;
    }
}

/// the answer of a `Help` on an expression definition: `name : ty`, its
/// type as written or inferred, its uses named from `names`; then its
/// documentation
pub struct ExprHelp<'a, Program>
where
    Program: ?Sized,
{
    pub def: &'a ExprDef,
    pub names: &'a Program,
}

impl<Program, Builder, Aux> Pretty<Builder, Aux> for ExprHelp<'_, Program>
where
    Program: Names + ?Sized,
    Builder: DocBuilder<Aux, Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        definition_variable(self.def.name())
            .append(Builder::space())
            .append(operator(":"))
            .append(Builder::softline())
            .append(help_ty(self.def.ty(), self.names).group())
            .append(help_doc(self.def.doc(), Ann::Documentation))
    }
}

impl Named for ExprDef {
    fn name(&self) -> &str {
        self.name.value()
    }
}

/// the span of its name
impl Spanned for ExprDef {
    fn span(&self) -> Span {
        self.name.span()
    }
}

// ============================================================================
// Expression Store
// ============================================================================

/// where the expression definitions are made, as `TypeStore`: declared (its
/// id, its name), then defined by its body, once;
/// between the calls, the store is free; documented by `Documented`
pub trait ExprStore {
    /// declare the expression definition `name`, after the others. Its id
    /// is valid at once, its body comes after
    fn declare_expr(&mut self, name: impl Into<Name>) -> ExprId;

    /// the declared expression definition `id` of the type `ty`, written by
    /// the user
    fn type_expr(&mut self, id: ExprId, ty: Type);

    /// the declared expression definition `id` stands for `body`; panics if
    /// it is already defined
    fn define_expr(&mut self, id: ExprId, body: Expression);

    /// the defined expression definition `id` stands for `body` instead: the
    /// inference, which types the numbers of a body; panics if it is
    /// declared only
    fn redefine_expr(&mut self, id: ExprId, body: Expression);
}

// ============================================================================
// Printing
// ============================================================================

/// an item: its documentation, `def name@id [: ty] := body`
impl<'n, Program, Builder> Pretty<Builder, &'n Program> for ExprDef
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program, Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        let names = *b.aux();
        let ty = match self.ty() {
            Some(ty) => Builder::line()
                .append(operator(":"))
                .append(Builder::space())
                .append(ty.pretty(b))
                .nest(4)
                .group(),
            None => Builder::nil(),
        };
        let line = keyword("def")
            .append(Builder::space())
            .append(
                definition_variable(reference(names, self.id()))
                    .append(ty)
                    .append(Builder::space())
                    .append(operator(":="))
                    .append(
                        Builder::line()
                            .append(self.body().pretty(b).group())
                            .nest(2),
                    ),
            )
            .group();
        doc_of(self)
            .map(|doc| doc.append(Builder::hardline()))
            .unwrap_or_else(Builder::nil)
            .append(line)
    }
}
