use crate::kir::module::Parent;
use crate::kir::{
    Documentation, DocumentedStore, ExprDef, ExprId, Module, ModuleId, Named, NamedStore, TypeDef,
    TypeId,
};
use pp::pretty::*;
use std::ops::Index;

// ============================================================================
// Program
// ============================================================================

/// every module resolved, indexed by `ModuleId`: what a module sees of the
/// others. A module is built apart (`new_module`), then added
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Program {
    modules: Vec<Module>,
}

impl Program {
    /// the id of the next module added
    pub fn next_id(&self) -> ModuleId {
        ModuleId(self.modules.len())
    }

    /// a new module named `name`, to add when built: its id is the next one
    pub fn new_module(&self, name: impl Into<String>) -> Module {
        Module::new(self.next_id(), name)
    }

    /// add `module`, made with the id `next_id` gave: the ids stay dense;
    /// each of its declarations is defined or left out
    pub fn add(&mut self, module: Module) -> ModuleId {
        let id = module.id();
        assert_eq!(id, self.next_id(), "a module is added with `next_id`");
        assert!(
            module.types().iter().all(|def| !def.state.is_pending()),
            "a declared type is defined or left out"
        );
        assert!(
            module.exprs().iter().all(|def| !def.state.is_pending()),
            "a declared expression is defined or left out"
        );
        self.modules.push(module);
        id
    }

    /// the module `id`
    pub fn module(&self, id: ModuleId) -> &Module {
        &self.modules[id.0]
    }

    /// as `module`, to change it
    fn module_mut(&mut self, id: ModuleId) -> &mut Module {
        &mut self.modules[id.0]
    }

    /// a use of the definition `id`: `name@id`
    pub fn reference<Id>(&self, id: Id) -> String
    where
        Id: Copy + std::fmt::Display + Into<DefOrModule>,
    {
        format!("{}@{id}", self.name_of(id))
    }

    /// the names of the modules from the root to `id`, separated by `.`: its
    /// name, while every module is at the root
    pub fn path(&self, id: ModuleId) -> String {
        let module = self.module(id);
        match module.parent() {
            Parent::Program => module.name().to_string(),
        }
    }
}

/// the expression definition `id`, of any module
impl Index<ExprId> for Program {
    type Output = ExprDef;

    fn index(&self, id: ExprId) -> &ExprDef {
        &self.module(id.parent)[id]
    }
}

/// the type definition `id`, of any module
impl Index<TypeId> for Program {
    type Output = TypeDef;

    fn index(&self, id: TypeId) -> &TypeDef {
        &self.module(id.parent)[id]
    }
}

/// any module or definition added, by its id
impl<Id> DocumentedStore<Id> for Program
where
    Id: Into<DefOrModule>,
{
    fn set_doc_of(&mut self, id: Id, doc: Documentation) {
        match id.into() {
            DefOrModule::Module(id) => self.module_mut(id).set_doc_of(id, doc),
            DefOrModule::Expr(id) => self.module_mut(id.parent).set_doc_of(id, doc),
            DefOrModule::Type(id) => self.module_mut(id.parent).set_doc_of(id, doc),
        }
    }
}

/// any module or definition added, by its id
impl<Id> NamedStore<Id> for Program
where
    Id: Into<DefOrModule>,
{
    fn name_of(&self, id: Id) -> &str {
        match id.into() {
            DefOrModule::Module(id) => self.module(id).name_of(id),
            DefOrModule::Expr(id) => self.module(id.parent).name_of(id),
            DefOrModule::Type(id) => self.module(id.parent).name_of(id),
        }
    }
}

/// the ids of the items of a program
pub enum DefOrModule {
    Module(ModuleId),
    Expr(ExprId),
    Type(TypeId),
}

impl From<ModuleId> for DefOrModule {
    fn from(id: ModuleId) -> Self {
        DefOrModule::Module(id)
    }
}

impl From<ExprId> for DefOrModule {
    fn from(id: ExprId) -> Self {
        DefOrModule::Expr(id)
    }
}

impl From<TypeId> for DefOrModule {
    fn from(id: TypeId) -> Self {
        DefOrModule::Type(id)
    }
}

// ============================================================================
// Printing
// ============================================================================

/// printed with `program`: a use only has the id of its definition, its name is
/// there
pub trait PrettyIn {
    fn pretty_in<'a>(&'a self, program: &'a Program, theme: &Theme) -> Doc<'a>;
}

/// `value`, to print with `program`
pub struct In<'a, T> {
    pub value: &'a T,
    pub program: &'a Program,
}

impl<T> Pretty for In<'_, T>
where
    T: PrettyIn,
{
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        self.value.pretty_in(self.program, theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::{AnyScope, Documented, ExprStore, Expression, Node, TypeStore};
    use crate::location::Span;

    fn node<T>(value: T) -> Node<T> {
        Node {
            value,
            span: Span::default(),
        }
    }

    /// define `name := x`, `x` being the first definition of the module
    fn define(module: &mut Module, name: &str) -> ExprId {
        let x = ExprId {
            parent: module.id(),
            item: 0,
        };
        let id = module.declare_expr(node(name.to_string()), Span::default());
        module.define_expr(id, Expression::variable(&AnyScope, node(x)));
        id
    }

    #[test]
    fn modules_with_their_definitions() {
        let mut program = Program::default();
        let mut a = program.new_module("a");
        let x = define(&mut a, "x");
        let y = define(&mut a, "y");
        program.add(a);
        let b = program.add(program.new_module("b"));
        assert_eq!(
            (x.to_string(), y.to_string(), b),
            ("0.0".into(), "0.1".into(), ModuleId(1))
        );
        assert_eq!(program.name_of(y), "y");
        assert_eq!(program.name_of(b), "b");
        program.set_doc_of(b, vec!["b".to_string()].into());
        let program = program.with_doc_of(y, vec!["y".to_string()].into());
        assert_eq!(program.module(b).doc().lines(), ["b"]);
        assert_eq!(program[y].doc().lines(), ["y"]);
        assert_eq!(program.reference(x), "x@0.0");
        assert_eq!(program.path(b), "b");
        let shown = In {
            value: program[y].body().expect("a body"),
            program: &program,
        };
        assert_eq!(shown.make_string(&Theme::default()), "x@0.0");
    }

    #[test]
    #[should_panic(expected = "a module is added with `next_id`")]
    fn ids_stay_dense() {
        Program::default().add(Module::new(ModuleId(3), "a"));
    }

    #[test]
    #[should_panic(expected = "a declared type is defined or left out")]
    fn a_type_declared_only() {
        let mut program = Program::default();
        let mut a = program.new_module("a");
        a.declare_type(node("T".to_string()), Span::default());
        program.add(a);
    }

    #[test]
    #[should_panic(expected = "a declared expression is defined or left out")]
    fn an_expression_declared_only() {
        let mut program = Program::default();
        let mut a = program.new_module("a");
        a.declare_expr(node("x".to_string()), Span::default());
        program.add(a);
    }
}
