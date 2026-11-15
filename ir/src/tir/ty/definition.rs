use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::tir::expression::definition::help_doc;
use crate::tir::{
    Documentation, Documented, Named, NamedStore, Names, Node, PrettyIn, TypeAnnotation, TypeId,
};
use pp::pretty::*;

// ============================================================================
// Type Definition
// ============================================================================

/// `name := ty`, as `kir::TypeDef`, its type always there, as given
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDef {
    id: TypeId,
    /// defined name and its span
    name: Node<String>,
    /// span of the whole definition (`T := nat`)
    span: Span,
    /// empty when there is none
    doc: Documentation,
    ty: TypeAnnotation,
}

impl TypeDef {
    /// the definition `id`, `name := ty`: the span of `name`, no
    /// documentation
    pub fn new(id: TypeId, name: Node<String>, ty: TypeAnnotation) -> Self {
        TypeDef {
            id,
            span: name.span,
            name,
            doc: Documentation::default(),
            ty,
        }
    }

    /// of the span `span`, replacing its span
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }

    /// of the span `span`, replacing its span
    pub fn with_span(mut self, span: Span) -> Self {
        self.set_span(span);
        self
    }

    /// its id
    pub fn id(&self) -> TypeId {
        self.id
    }

    /// the span of its name
    pub fn name_span(&self) -> Span {
        self.name.span
    }

    /// the type it stands for, as given
    pub fn ty(&self) -> &TypeAnnotation {
        &self.ty
    }
}

/// `name@id := ty`
impl PrettyIn for TypeDef {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        theme
            .ty_var(&reference(names, self.id))
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(
                Doc::softline()
                    .append(self.ty.pretty_in(names, theme).group())
                    .nest(2),
            )
    }
}

/// the answer of a `Help` on a type definition: `name := ty`, as given, its
/// uses named from `names`; then its documentation
pub struct TypeHelp<'a> {
    pub def: &'a TypeDef,
    pub names: &'a dyn Names,
}

impl Pretty for TypeHelp<'_> {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        theme
            .ty_var(&self.def.name())
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(Doc::softline())
            .append(help_ty(self.def.ty(), self.names, theme).group())
            .append(help_doc(self.def.doc(), theme))
    }
}

/// the type of a definition in the answer of a `Help`, as given: its uses
/// named from `names`, without their id
pub(crate) fn help_ty<'a>(ty: &'a TypeAnnotation, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
    match ty {
        TypeAnnotation::Builtin(builtin) => builtin.value.pretty(theme),
        TypeAnnotation::Variable(var) => {
            theme.ty_var(&NamedStore::<TypeId>::name_of(names, var.value))
        }
    }
}

impl Documented for TypeDef {
    fn doc(&self) -> &Documentation {
        &self.doc
    }

    fn set_doc(&mut self, doc: Documentation) {
        self.doc = doc;
    }
}

impl Named for TypeDef {
    fn name(&self) -> &str {
        &self.name.value
    }
}

impl Spanned for TypeDef {
    fn span(&self) -> Span {
        self.span
    }
}
