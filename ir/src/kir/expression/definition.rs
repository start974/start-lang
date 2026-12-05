//! The definition of an expression: its identifier, its definition and the store of them.

use crate::kir::printer::{Pretty, doc_of};
use crate::kir::{
    Documentation, Documented, Expression, ModuleId, Name, Named, Names, State, Type, reference,
};
use crate::location::{Span, Spanned};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateError, AnnotateExpressionVariable, AnnotateKeyword,
    AnnotateNumber, AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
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
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateError<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let name = reference(*b.aux(), self.id());
        let doc = doc_of(b, self)
            .map(|doc| doc.append(Builder::hardline()))
            .unwrap_or_else(Builder::nil);
        let ty = match self.ty() {
            Some(ty) => Builder::line()
                .append(RcDoc::text(":").annotate_symbol())
                .append(Builder::space())
                .append(ty.pretty(b))
                .nest(4)
                .group(),
            None => Builder::nil(),
        };
        let body = Builder::line()
            .append(self.body().pretty(b).group())
            .nest(2);
        let content = RcDoc::text(name)
            .annotate_definition_variable()
            .append(ty)
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_symbol())
            .append(body);
        let definition = RcDoc::text("def")
            .annotate_keyword()
            .append(Builder::space())
            .append(content)
            .group();
        doc.append(definition)
    }
}
