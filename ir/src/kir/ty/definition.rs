//! The definition of a type: its identifier, its definition and the store of them.

use crate::kir::printer::{Pretty, doc_of};
use crate::kir::{Documentation, Documented, ModuleId, Name, Named, Names, State, Type, reference};
use crate::location::{Span, Spanned};
use crate::printer::{
    AnnotateDocumentation, AnnotateError, AnnotateKeyword, AnnotateSymbol, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder,
};
use pretty::RcDoc;
use std::fmt;

// ============================================================================
// Type Identifier
// ============================================================================

/// identifier of a type definition, given by the resolution: its module
/// (`parent`), and its index among the type definitions of the module (shown
/// `parent.item`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeId {
    pub(crate) parent: ModuleId,
    pub(crate) item: usize,
}

impl TypeId {
    /// the module of the definition
    pub fn parent(&self) -> ModuleId {
        self.parent
    }
}

impl fmt::Display for TypeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.parent, self.item)
    }
}

// ============================================================================
// Type Definition
// ============================================================================

/// `name := ty`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDef {
    id: TypeId,
    /// defined name, its span the one of the definition
    name: Name,
    /// empty when there is none
    doc: Documentation,
    /// declared, then defined
    pub(in crate::kir) state: State<Type>,
}

impl TypeDef {
    /// declared by its store (`TypeStore::declare_type`), which gives its
    /// id: without documentation nor type
    pub(in crate::kir) fn new(id: TypeId, name: Name) -> Self {
        TypeDef {
            id,
            name,
            doc: Documentation::default(),
            state: State::Declared,
        }
    }

    /// its id
    pub fn id(&self) -> TypeId {
        self.id
    }

    /// the type it stands for (`Type::error` for one in error); panics if it
    /// is declared only
    pub fn ty(&self) -> &Type {
        self.state.get()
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
// Type Store
// ============================================================================

/// where the type definitions are made: a definition is declared (its id,
/// its name), then defined by its type, once. Between
/// the calls, the store is free: the type of a definition can use the scope
/// of the store. Documented by `Documented`
pub trait TypeStore {
    /// declare the type definition `name`, after the others. Its id is
    /// valid at once, its type comes after; panics if `name` is fresh (a
    /// type always has a written name)
    fn declare_type(&mut self, name: impl Into<Name>) -> TypeId;

    /// the declared type definition `id` stands for `ty`; panics if it is
    /// already defined
    fn define_type(&mut self, id: TypeId, ty: Type);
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
        + AnnotateError<'x, Builder::Annot>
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
