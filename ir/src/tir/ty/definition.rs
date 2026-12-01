use crate::kir::reference;
use crate::kir::ty::definition::help_doc;
use crate::location::{Span, Spanned};
use crate::printer::DocBuilder;
use crate::tir::printer::{
    Ann, Pretty, definition_variable, doc_of, keyword, operator, type_builtin, type_variable,
};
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
pub struct TypeHelp<'a, Program>
where
    Program: ?Sized,
{
    pub def: &'a TypeDef,
    pub names: &'a Program,
}

impl<Program, Builder, Aux> Pretty<Builder, Aux> for TypeHelp<'_, Program>
where
    Program: Names + ?Sized,
    Builder: DocBuilder<Aux, Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        definition_variable(self.def.name())
            .append(Builder::space())
            .append(operator(":="))
            .append(Builder::softline())
            .append(help_ty(self.def.ty(), self.names).group())
            .append(help_doc(self.def.doc(), Ann::Documentation))
    }
}

/// the type of a definition in the answer of a `Help`, as given: its uses
/// named from `names`, without their id
pub(crate) fn help_ty<'a, Program>(ty: &'a TypeAnnotation, names: &'a Program) -> RcDoc<'a, Ann>
where
    Program: Names + ?Sized,
{
    match ty {
        TypeAnnotation::Builtin(builtin) => type_builtin(builtin.value.source_name()),
        TypeAnnotation::Variable(var) => {
            type_variable(NamedStore::<TypeId>::name_of(names, var.value))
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

// ============================================================================
// Printing
// ============================================================================

/// an item: its documentation, `type name@id := ty`
impl<'n, Program, Builder> Pretty<Builder, &'n Program> for TypeDef
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program, Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        let names = *b.aux();
        let line = keyword("type")
            .append(Builder::space())
            .append(
                type_variable(reference(names, self.id()))
                    .append(Builder::space())
                    .append(operator(":="))
                    .append(
                        Builder::softline()
                            .append(self.ty().pretty(b).group())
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
