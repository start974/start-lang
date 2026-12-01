use crate::kir::printer::{
    Ann, Pretty, definition_variable, doc_of, keyword, operator, type_builtin, type_variable,
};
use crate::kir::{
    Documentation, Documented, ModuleId, Name, Named, NamedStore, Names, State, Type, reference,
};
use crate::location::{Span, Spanned};
use crate::printer::DocBuilder;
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

/// the answer of a `Help` on a type definition: `name := ty`, as written,
/// its uses named from `names`; then its documentation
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
            .append(help_ty(Some(self.def.ty()), self.names).group())
            .append(help_doc(self.def.doc(), Ann::Documentation))
    }
}

/// the type of a definition in the answer of a `Help`, as written: its uses
/// named from `names`, without their id
pub(crate) fn help_ty<'a, Program>(ty: Option<&'a Type>, names: &'a Program) -> RcDoc<'a, Ann>
where
    Program: Names + ?Sized,
{
    match ty {
        Some(Type::Builtin(builtin)) => type_builtin(builtin.value.source_name()),
        Some(Type::Variable(var)) => type_variable(NamedStore::<TypeId>::name_of(names, var.value)),
        Some(Type::Error(_)) => RcDoc::text("<error>"),
        None => RcDoc::nil(),
    }
}

/// the documentation of a definition under the answer of a `Help`
pub(crate) fn help_doc<A>(doc: &Documentation, ann: A) -> RcDoc<'_, A>
where
    A: Copy,
{
    if doc.is_empty() {
        return RcDoc::nil();
    }
    let lines = doc
        .lines()
        .into_iter()
        .map(|line| RcDoc::text(line).annotate(ann));
    RcDoc::hardline()
        .append(RcDoc::intersperse(lines, RcDoc::hardline()).group())
        .nest(2)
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
