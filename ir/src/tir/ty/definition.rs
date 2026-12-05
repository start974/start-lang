//! The definition of a type: its name, its documentation and the type it stands for.

use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::printer::{
    AnnotateDocumentation, AnnotateKeyword, AnnotateSymbol, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder,
};
use crate::tir::printer::{Pretty, doc_of};
use crate::tir::{Documentation, Documented, Name, Named, Names, TypeAnnotation, TypeId};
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

// ============================================================================
// Printing
// ============================================================================

/// an item: its documentation, `type name@id := ty`
impl<'n, Program, Builder> Pretty<Builder, &'n Program> for TypeDef
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let name = reference(*b.aux(), self.id());
        let doc = doc_of(b, self)
            .map(|doc| doc.append(Builder::hardline()))
            .unwrap_or_else(Builder::nil);
        let ty = Builder::softline()
            .append(self.ty().pretty(b).group())
            .nest(2);
        let content = RcDoc::text(name)
            .annotate_type_variable()
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_symbol())
            .append(ty);
        let definition = RcDoc::text("type")
            .annotate_keyword()
            .append(Builder::space())
            .append(content)
            .group();
        doc.append(definition)
    }
}
