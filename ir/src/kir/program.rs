use crate::kir::module::Parent;
use crate::kir::{
    Documentation, DocumentedStore, ExprDef, ExprId, Module, ModuleId, ModuleStore, Named,
    NamedStore, Scope, TypeDef, TypeId,
};
use crate::location::SourceId;
use pp::pretty::*;
use std::ops::Index;

// ============================================================================
// Program
// ============================================================================

/// every module, indexed by `ModuleId`: what a module sees of the others.
/// Its modules are made by its `ModuleStore`
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Program {
    modules: Vec<Module>,
}

impl Program {
    /// its modules, in the order of their ids, the one being built included
    pub fn modules(&self) -> &[Module] {
        &self.modules
    }

    /// the module `id`
    pub fn module(&self, id: ModuleId) -> &Module {
        &self.modules[id.0]
    }

    /// as `module`, to change it, defined or not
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

// ============================================================================
// Module Store
// ============================================================================

impl ModuleStore for Program {
    fn declare_module(&mut self, source: SourceId) -> ModuleId {
        let id = ModuleId(self.modules.len());
        let module = Module::new(id, source);
        // a path stands for one module: every module is at the root
        assert!(
            self.modules.iter().all(|m| m.name() != module.name()),
            "the module {} is declared once",
            module.name()
        );
        self.modules.push(module);
        id
    }

    fn building(&mut self, id: ModuleId) -> &mut Module {
        let module = self.module_mut(id);
        assert!(!module.defined, "a module built until it is defined");
        module
    }

    fn define_module(&mut self, id: ModuleId) {
        let module = self.building(id);
        assert!(
            module.types().iter().all(|def| !def.state.is_pending()),
            "a declared type is defined or left out"
        );
        assert!(
            module.exprs().iter().all(|def| !def.state.is_pending()),
            "a declared expression is defined or left out"
        );
        module.defined = true;
    }
}

/// the expression definitions of its modules, built or defined
impl Scope<ExprId> for Program {
    fn has(&self, id: ExprId) -> bool {
        self.modules.get(id.parent.0).is_some_and(|m| m.has(id))
    }
}

/// the type definitions of its modules, built or defined
impl Scope<TypeId> for Program {
    fn has(&self, id: TypeId) -> bool {
        self.modules.get(id.parent.0).is_some_and(|m| m.has(id))
    }
}

/// any module or definition, by its id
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

/// any module or definition, by its id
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
        let a = program.declare_module(SourceId::File("a".into()));
        let x = define(program.building(a), "x");
        let y = define(program.building(a), "y");
        program.define_module(a);
        let b = program.declare_module(SourceId::File("b".into()));
        program.define_module(b);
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
    #[should_panic(expected = "the module a is declared once")]
    fn a_module_name_is_declared_once() {
        let mut program = Program::default();
        let a = program.declare_module(SourceId::File("a".into()));
        program.define_module(a);
        program.declare_module(SourceId::File("a".into()));
    }

    #[test]
    fn grown_module_by_module() {
        let mut program = Program::default();
        let ids = ["a", "b", "c"].map(|name| {
            let id = program.declare_module(SourceId::File(name.into()));
            program.define_module(id);
            id
        });
        assert_eq!(ids, [ModuleId(0), ModuleId(1), ModuleId(2)]);
        assert_eq!(program.path(ids[2]), "c");
        let modules: Vec<_> = program
            .modules()
            .iter()
            .map(|m| (m.id(), m.name()))
            .collect();
        assert_eq!(modules, [(ids[0], "a"), (ids[1], "b"), (ids[2], "c")]);
    }

    #[test]
    #[should_panic(expected = "a module built until it is defined")]
    fn a_module_built_after_it_is_defined() {
        let mut program = Program::default();
        let a = program.declare_module(SourceId::File("a".into()));
        program.define_module(a);
        program.building(a);
    }

    #[test]
    #[should_panic(expected = "a module built until it is defined")]
    fn a_module_defined_twice() {
        let mut program = Program::default();
        let a = program.declare_module(SourceId::File("a".into()));
        program.define_module(a);
        program.define_module(a);
    }

    #[test]
    #[should_panic(expected = "a declared type is defined or left out")]
    fn a_type_declared_only() {
        let mut program = Program::default();
        let a = program.declare_module(SourceId::File("a".into()));
        program
            .building(a)
            .declare_type(node("T".to_string()), Span::default());
        program.define_module(a);
    }

    #[test]
    #[should_panic(expected = "a declared expression is defined or left out")]
    fn an_expression_declared_only() {
        let mut program = Program::default();
        let a = program.declare_module(SourceId::File("a".into()));
        program
            .building(a)
            .declare_expr(node("x".to_string()), Span::default());
        program.define_module(a);
    }

    #[test]
    fn the_scope_of_a_module_being_built() {
        let mut program = Program::default();
        let a = program.declare_module(SourceId::File("a".into()));
        let x = define(program.building(a), "x");
        let t = program
            .building(a)
            .declare_type(node("T".to_string()), Span::default());
        program.building(a).leave_out_type(t);
        program.define_module(a);
        let b = program.declare_module(SourceId::File("b".into()));
        let y = define(program.building(b), "y");
        // of the module being built, of a previous module
        assert!(program.has(y) && program.has(x) && program.has(t));
        // the next item of the module, of a previous module
        let next = |parent, item| ExprId { parent, item };
        assert!(!program.has(next(b, 1)) && !program.has(next(a, 1)));
        assert!(!program.has(TypeId { parent: b, item: 0 }));
        // the next module
        assert!(!program.has(next(ModuleId(2), 0)));
    }
}
