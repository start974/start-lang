use crate::kir::{Documentation, ModuleId, Node, PrettyIn, Program, Type};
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
    pub(in crate::kir) parent: ModuleId,
    pub(in crate::kir) item: usize,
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
    doc: Option<Documentation>,
    state: State,
}

/// a type definition is declared, then defined or left out, once
#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Declared,
    Defined(Type),
    /// it has an error (reported): the definition keeps its id, its uses
    /// fail without an error of their own
    LeftOut,
}

impl TypeDef {
    /// declared by its store (`TypeStore::declare_type`), which gives its
    /// id: without documentation nor type
    pub(in crate::kir) fn new(id: TypeId, name: Node<String>, span: Span) -> Self {
        TypeDef {
            id,
            name,
            span,
            doc: None,
            state: State::Declared,
        }
    }

    /// documented by `doc`
    pub(in crate::kir) fn set_doc(&mut self, doc: Documentation) {
        self.doc = Some(doc);
    }

    /// standing for `ty`
    pub(in crate::kir) fn define(&mut self, ty: Type) {
        self.finish(State::Defined(ty));
    }

    /// left without type
    pub(in crate::kir) fn leave_out(&mut self) {
        self.finish(State::LeftOut);
    }

    /// declared only: neither defined nor left out
    pub(in crate::kir) fn is_pending(&self) -> bool {
        self.state == State::Declared
    }

    fn finish(&mut self, state: State) {
        assert_eq!(self.state, State::Declared, "a type defined once");
        self.state = state;
    }

    /// its id
    pub fn id(&self) -> TypeId {
        self.id
    }

    /// defined name and its span
    pub fn name(&self) -> &Node<String> {
        &self.name
    }

    /// its documentation
    pub fn doc(&self) -> Option<&Documentation> {
        self.doc.as_ref()
    }

    /// the type it stands for, none when it has an error
    pub fn ty(&self) -> Option<&Type> {
        match &self.state {
            State::Defined(ty) => Some(ty),
            State::Declared | State::LeftOut => None,
        }
    }
}

/// `name@id := ty`
impl PrettyIn for TypeDef {
    fn pretty_in<'a>(&'a self, program: &'a Program, theme: &Theme) -> Doc<'a> {
        let ty = match self.ty() {
            Some(ty) => ty.pretty_in(program, theme).group(),
            None => Doc::nil(),
        };
        theme
            .ty_var(&program.reference(self.id))
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(Doc::softline().append(ty).nest(2))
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
/// of the store
pub trait TypeStore {
    /// declare the type definition `name`, after the others; `span` is the
    /// whole definition. Its id is valid at once, its type comes after
    fn declare_type(&mut self, name: Node<String>, span: Span) -> TypeId;

    /// the declared type definition `id` documented by `doc`
    fn document_type(&mut self, id: TypeId, doc: Documentation);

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
    use crate::kir::{Command, CommandKind, In, Module, TypeStore};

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
        let mut program = Program::default();
        let mut module = Module::new(program.next_id(), "m");
        let doc: Documentation = vec!["d".to_string()].into();
        let id = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 8));
        // declared: its id is valid, it has no type yet
        assert_eq!(module.ty(id).ty(), None);
        module.document_type(id, doc.clone());
        module.define_type(id, nat(5, 8));
        module.command(Command {
            kind: CommandKind::Define(id.into()),
            span: Span::new(0, 9),
        });
        program.add(module);

        let n = program.ty(id);
        assert_eq!((n.id(), id.to_string()), (id, "0.0".to_string()));
        assert_eq!(n.name().value, "N");
        assert_eq!((n.doc(), n.span()), (Some(&doc), Span::new(0, 8)));
        assert_eq!(n.ty(), Some(&nat(5, 8)));
        let shown = In {
            value: program.module(id.parent),
            program: &program,
        };
        assert_eq!(
            shown.make_string(&Theme::default()),
            "(** d *)\nType N@0.0 := nat."
        );
    }

    #[test]
    fn left_out_it_has_an_error() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module.declare_type(node("E".to_string(), 0, 1), Span::new(0, 4));
        module.leave_out_type(id);
        let def = module.ty(id);
        assert_eq!((def.ty(), def.doc(), def.is_pending()), (None, None, false));
    }

    #[test]
    fn documented_again_the_last_wins() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 1));
        module.document_type(id, vec!["a".to_string()].into());
        module.document_type(id, vec!["b".to_string()].into());
        assert_eq!(module.ty(id).doc(), Some(&vec!["b".to_string()].into()));
    }

    #[test]
    #[should_panic(expected = "a type defined once")]
    fn defined_twice() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 1));
        module.define_type(id, nat(0, 1));
        module.define_type(id, nat(0, 1));
    }

    #[test]
    #[should_panic(expected = "a type defined once")]
    fn defined_after_left_out() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module.declare_type(node("N".to_string(), 0, 1), Span::new(0, 1));
        module.leave_out_type(id);
        module.define_type(id, nat(0, 1));
    }
}
