use crate::kir::ty::definition::help_doc;
use crate::location::{Span, Spanned};
use crate::tir::printer::{Ann, Pretty};
use crate::tir::{
    Documentation, Documented, Name, Named, NamedStore, Names, TypeAnnotation, TypeId,
};
use pretty::RcDoc;

// ============================================================================
// Type Definition
// ============================================================================

/// `name := ty`, as `kir::TypeDef`, its type always there, as given
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDef {
    id: TypeId,
    /// defined name, its span the one of the definition
    name: Name,
    /// empty when there is none
    doc: Documentation,
    ty: TypeAnnotation,
}

impl TypeDef {
    /// the definition `id`, `name := ty`, no documentation
    pub fn new(id: TypeId, name: Name, ty: TypeAnnotation) -> Self {
        TypeDef {
            id,
            name,
            doc: Documentation::default(),
            ty,
        }
    }

    /// its id
    pub fn id(&self) -> TypeId {
        self.id
    }

    /// the type it stands for, as given
    pub fn ty(&self) -> &TypeAnnotation {
        &self.ty
    }
}

/// the answer of a `Help` on a type definition: `name := ty`, as given, its
/// uses named from `names`; then its documentation
pub struct TypeHelp<'a, N>
where
    N: ?Sized,
{
    pub def: &'a TypeDef,
    pub names: &'a N,
}

impl<N> Pretty for TypeHelp<'_, N>
where
    N: Names + ?Sized,
{
    type Ann = Ann;

    fn pretty(&self) -> RcDoc<'_, Ann> {
        RcDoc::text(self.def.name())
            .annotate(Ann::DefinitionVariable)
            .append(RcDoc::space())
            .append(RcDoc::text(":=").annotate(Ann::Operator))
            .append(RcDoc::softline())
            .append(help_ty(self.def.ty(), self.names).group())
            .append(help_doc(self.def.doc(), Ann::Documentation))
    }
}

/// the type of a definition in the answer of a `Help`, as given: its uses
/// named from `names`, without their id
pub(crate) fn help_ty<'a, N>(ty: &'a TypeAnnotation, names: &'a N) -> RcDoc<'a, Ann>
where
    N: Names + ?Sized,
{
    match ty {
        TypeAnnotation::Builtin(builtin) => {
            RcDoc::text(builtin.value.source_name()).annotate(Ann::TypeBuiltin)
        }
        TypeAnnotation::Variable(var) => {
            RcDoc::text(NamedStore::<TypeId>::name_of(names, var.value)).annotate(Ann::TypeVariable)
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
        self.name.value()
    }
}

/// the span of its name
impl Spanned for TypeDef {
    fn span(&self) -> Span {
        self.name.span()
    }
}
