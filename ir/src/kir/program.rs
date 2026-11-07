use crate::kir::module::Parent;
use crate::kir::{DefId, ExprDef, ExprId, Module, ModuleId, Node, TypeDef, TypeId};
use pp::pretty::*;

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
            module.types().iter().all(|def| !def.is_pending()),
            "a declared type is defined or left out"
        );
        assert!(
            module.exprs().iter().all(|def| !def.is_pending()),
            "a declared expression is defined or left out"
        );
        self.modules.push(module);
        id
    }

    /// the module `id`
    pub fn module(&self, id: ModuleId) -> &Module {
        &self.modules[id.0]
    }

    /// the expression definition `id`, of any module
    pub fn expr(&self, id: ExprId) -> &ExprDef {
        self.module(id.parent).expr(id)
    }

    /// the type definition `id`, of any module
    pub fn ty(&self, id: TypeId) -> &TypeDef {
        self.module(id.parent).ty(id)
    }

    /// the defined name of `id`, of any module, and its span
    pub fn def_name(&self, id: impl Into<DefId>) -> &Node<String> {
        let id = id.into();
        self.module(id.module()).def_name(id)
    }

    /// a use of the definition `id`: `name@id`
    pub fn reference(&self, id: impl Into<DefId>) -> String {
        let id = id.into();
        format!("{}@{id}", self.def_name(id).value)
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
    use crate::kir::{AnyScope, ExprStore, Expression, TypeStore};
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
        assert_eq!(program.def_name(y).value, "y");
        assert_eq!(program.reference(x), "x@0.0");
        assert_eq!(program.path(b), "b");
        let shown = In {
            value: program.expr(y).body().expect("a body"),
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
