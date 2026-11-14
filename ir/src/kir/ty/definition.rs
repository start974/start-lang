use crate::kir::{
    Documentation, Documented, ModuleId, Named, NamedStore, Names, Node, PrettyIn, State, Type,
    TypeKind, reference,
};
use crate::location::{Span, Spanned};
use pp::pretty::*;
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
    /// defined name and its span
    name: Node<String>,
    /// span of the whole definition (`T := nat`)
    span: Span,
    /// empty when there is none
    doc: Documentation,
    /// declared, then defined or left out
    pub(in crate::kir) state: State<Type>,
}

impl TypeDef {
    /// declared by its store (`TypeStore::declare_type`), which gives its
    /// id: without documentation nor type
    pub(in crate::kir) fn new(id: TypeId, name: Node<String>, span: Span) -> Self {
        TypeDef {
            id,
            name,
            span,
            doc: Documentation::default(),
            state: State::Declared,
        }
    }

    /// its id
    pub fn id(&self) -> TypeId {
        self.id
    }

    /// the span of its name
    pub fn name_span(&self) -> Span {
        self.name.span
    }

    /// the type it stands for, none when it has an error
    pub fn ty(&self) -> Option<&Type> {
        self.state.get()
    }
}

/// `name@id := ty`
impl PrettyIn for TypeDef {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        let ty = match self.ty() {
            Some(ty) => ty.pretty_in(names, theme).group(),
            None => Doc::nil(),
        };
        theme
            .ty_var(&reference(names, self.id))
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(Doc::softline().append(ty).nest(2))
    }
}

/// the answer of a `Help` on a type definition: `name := ty`, as written,
/// its uses named from `names`; then its documentation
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

/// the type of a definition in the answer of a `Help`, as written: its uses
/// named from `names`, without their id
pub(crate) fn help_ty<'a>(ty: Option<&'a Type>, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
    match ty.map(Type::kind) {
        Some(TypeKind::Builtin(builtin)) => builtin.value.pretty(theme),
        Some(TypeKind::Variable(var)) => {
            theme.ty_var(&NamedStore::<TypeId>::name_of(names, var.value))
        }
        Some(TypeKind::Error(_)) => Doc::text("<error>"),
        None => Doc::nil(),
    }
}

/// the documentation of a definition under the answer of a `Help`
pub(crate) fn help_doc<'a>(doc: &'a Documentation, theme: &Theme) -> Doc<'a> {
    match doc.is_empty() {
        true => Doc::nil(),
        false => Doc::hardline().append(doc.pretty(theme)).nest(2),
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

// ============================================================================
// Type Store
// ============================================================================

/// where the type definitions are made: a definition is declared (its id,
/// its name), then defined by its type or left out (an error), once. Between
/// the calls, the store is free: the type of a definition can use the scope
/// of the store. Documented by `Documented`
pub trait TypeStore {
    /// declare the type definition `name`, after the others; `span` is the
    /// whole definition. Its id is valid at once, its type comes after
    fn declare_type(&mut self, name: Node<String>, span: Span) -> TypeId;

    /// the declared type definition `id` stands for `ty`; panics if it is
    /// already defined or left out
    fn define_type(&mut self, id: TypeId, ty: Type);

    /// the declared type definition `id` left without type: it has an error
    /// (reported), its uses fail without an error of their own; panics if it
    /// is already defined or left out
    fn leave_out_type(&mut self, id: TypeId);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::BuiltinType;
    use crate::kir::{Command, DocumentedStore, In, Module, TypeStore};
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
        let id = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 8));
        // declared: its id is valid, it has no type yet
        assert_eq!(module[id].ty(), None);
        module.set_doc_of(id, doc.clone());
        module.define_type(id, nat(5, 8));
        module.command(Command::define_type(&module, id));
        module.define();

        let n = &module[id];
        assert_eq!((n.id(), id.to_string()), (id, "0.0".to_string()));
        assert_eq!(n.name(), "N");
        assert_eq!((n.doc(), n.span()), (&doc, Span::new(0, 8)));
        assert_eq!(n.ty(), Some(&nat(5, 8)));
        let shown = In {
            value: &module,
            names: &module,
        };
        assert_eq!(
            shown.make_string(&Theme::default()),
            "(** d *)\nType N@0.0 := nat."
        );
    }

    #[test]
    fn left_out_it_has_an_error() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_type(node("E".to_string(), 0, 1), Span::new(0, 4));
        module.leave_out_type(id);
        let def = &module[id];
        assert_eq!(
            (def.ty(), def.doc().is_empty(), def.state.is_pending()),
            (None, true, false)
        );
    }

    #[test]
    fn documented_again_the_last_wins() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 1));
        module.set_doc_of(id, vec!["a".to_string()].into());
        module.set_doc_of(id, vec!["b".to_string()].into());
        assert_eq!(module[id].doc(), &vec!["b".to_string()].into());
    }

    #[test]
    #[should_panic(expected = "a definition defined once")]
    fn defined_twice() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 1));
        module.define_type(id, nat(0, 1));
        module.define_type(id, nat(0, 1));
    }

    #[test]
    #[should_panic(expected = "a definition defined once")]
    fn defined_after_left_out() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 1));
        module.leave_out_type(id);
        module.define_type(id, nat(0, 1));
    }
}
