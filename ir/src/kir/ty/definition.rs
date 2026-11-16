use crate::kir::printer::{Ann, Pretty};
use crate::kir::{
    Documentation, Documented, ModuleId, Name, Named, NamedStore, Names, State, Type, TypeKind,
};
use crate::location::{Span, Spanned};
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
            .annotate(Ann::DefVar)
            .append(RcDoc::space())
            .append(RcDoc::text(":=").annotate(Ann::Operator))
            .append(RcDoc::softline())
            .append(help_ty(Some(self.def.ty()), self.names).group())
            .append(help_doc(self.def.doc(), Ann::Documentation))
    }
}

/// the type of a definition in the answer of a `Help`, as written: its uses
/// named from `names`, without their id
pub(crate) fn help_ty<'a, N>(ty: Option<&'a Type>, names: &'a N) -> RcDoc<'a, Ann>
where
    N: Names + ?Sized,
{
    match ty.map(Type::kind) {
        Some(TypeKind::Builtin(builtin)) => {
            RcDoc::text(builtin.value.source_name()).annotate(Ann::BuiltinType)
        }
        Some(TypeKind::Variable(var)) => {
            RcDoc::text(NamedStore::<TypeId>::name_of(names, var.value)).annotate(Ann::TyVar)
        }
        Some(TypeKind::Error(_)) => RcDoc::text("<error>"),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::BuiltinType;
    use crate::kir::printer::{In, Plain, Printer};
    use crate::kir::{Command, DocumentedStore, Module, Node, TypeStore};
    use crate::location::SourceId;

    fn node<T>(value: T, start: usize, end: usize) -> Node<T> {
        Node {
            value,
            span: Span::new(start, end),
        }
    }

    fn nat(start: usize, end: usize) -> Type {
        Type::builtin(node(BuiltinType::Nat, start, end))
    }

    #[test]
    fn a_type_declared_then_defined() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let doc: Documentation = vec!["d".to_string()].into();
        let id = module.declare_type(node("N".to_string(), 0, 1));
        // declared: its id is valid, it has no type yet
        assert!(module[id].state.is_pending());
        module.set_doc_of(id, doc.clone());
        module.define_type(id, nat(5, 8));
        module.command(Command::define_type(&module, id));
        module.define();

        let n = &module[id];
        assert_eq!((n.id(), id.to_string()), (id, "0.0".to_string()));
        assert_eq!(n.name(), "N");
        assert_eq!((n.doc(), n.span()), (&doc, Span::new(0, 1)));
        assert_eq!(n.ty(), &nat(5, 8));
        let shown = In {
            value: &module,
            names: &module,
        };
        assert_eq!(
            Plain.to_string(&shown),
            "module m@0\n\n(* --- types --- *)\n(** d *)\ntype N@0.0 := nat\n\n(* --- expressions --- *)\n\n(* --- commands --- *)\ndefine N@0.0"
        );
    }

    #[test]
    fn documented_again_the_last_wins() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_type(node("N".to_string(), 0, 1));
        module.set_doc_of(id, vec!["a".to_string()].into());
        module.set_doc_of(id, vec!["b".to_string()].into());
        assert_eq!(module[id].doc(), &vec!["b".to_string()].into());
    }

    #[test]
    #[should_panic(expected = "a definition defined once")]
    fn defined_twice() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_type(node("N".to_string(), 0, 1));
        module.define_type(id, nat(0, 1));
        module.define_type(id, nat(0, 1));
    }

    #[test]
    #[should_panic(expected = "a definition defined")]
    fn read_while_declared_only() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_type(node("N".to_string(), 0, 1));
        module[id].ty();
    }

    #[test]
    #[should_panic(expected = "a type has a written name")]
    fn a_fresh_type() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        module.declare_type(Name::fresh());
    }
}
