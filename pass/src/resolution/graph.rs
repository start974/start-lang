//! The dependency graph of a file, on its `sir`: a vertex per definition of
//! the file, the target of each use of a name, an edge from a definition to
//! each definition of the file it uses.

use super::env::Env;
use super::error::{
    Cycle, DefinedTwice, Error, Expected, LEFT_OUT_COMMAND, NotFound, REPLACED, WrongKind,
};
use diagnostic::Partial;
use ir::kir;
use ir::location::Span;
use ir::sir;
use std::collections::HashMap;

/// a definition of the file
#[derive(Debug, Clone, Copy)]
pub enum Def<'a> {
    Expr(&'a sir::definition::Expression),
    Type(&'a sir::definition::Type),
}

impl<'a> Def<'a> {
    /// the definition `def`
    pub fn of(def: &'a sir::Definition) -> Self {
        match def {
            sir::Definition::Expression(def) => Def::Expr(def),
            sir::Definition::Type(def) => Def::Type(def),
        }
    }

    /// the name it defines
    pub fn name(&self) -> &'a sir::Node<String> {
        match self {
            Def::Expr(def) => {
                let sir::Pattern::Variable(name) = &def.pattern;
                name
            }
            Def::Type(def) => &def.name,
        }
    }
}

/// a vertex: a definition, and the index of its command in the file
#[derive(Debug, Clone, Copy)]
pub struct Vertex<'a> {
    pub command: usize,
    pub def: Def<'a>,
}

/// what a use of a name refers to
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// a definition of the file: the index of its vertex
    Vertex(usize),
    /// a definition of a previous module
    Previous(kir::DefId),
}

/// the dependency graph of a file
#[derive(Debug)]
pub struct Graph<'a> {
    /// the definitions, in source order; a second one of a name (`Code`)
    /// is not one
    vertices: Vec<Vertex<'a>>,
    /// the target of each use, by the span of its name; a use without
    /// target has an error
    uses: HashMap<Span, Target>,
    /// for each vertex, the vertices it uses (its written type, its body),
    /// each one once, in the order of the uses
    edges: Vec<Vec<usize>>,
    /// the vertex of each command, if it is one
    vertex_of: Vec<Option<usize>>,
}

impl<'a> Graph<'a> {
    /// the graph of `file`, its names in the scope of its kind, after the
    /// modules of `env`; with the errors of the names: not found (501), of
    /// the wrong kind (503), defined twice (504, `Code`)
    pub fn new(file: &'a sir::File, env: &Env) -> Partial<Self, Error> {
        let mut builder = Builder {
            env,
            graph: Graph {
                vertices: Vec::new(),
                uses: HashMap::new(),
                edges: Vec::new(),
                vertex_of: Vec::new(),
            },
            scope: HashMap::new(),
            errors: Vec::new(),
        };
        match &file.content {
            sir::Content::Code(code) => builder.code(&code.definitions, code.main.as_ref()),
            sir::Content::Sandbox(sandbox) => builder.sandbox(&sandbox.commands),
        }
        Partial::ok(builder.graph).with_errors(builder.errors)
    }

    /// the definitions of the file, in source order
    pub fn vertices(&self) -> &[Vertex<'a>] {
        &self.vertices
    }

    /// the vertices the vertex `v` uses
    pub fn edges(&self, v: usize) -> &[usize] {
        &self.edges[v]
    }

    /// the vertex of the command `command`, if it is one
    pub fn vertex(&self, command: usize) -> Option<usize> {
        self.vertex_of[command]
    }

    /// what the use of a name at `span` refers to, none if it has an error
    pub fn target(&self, span: Span) -> Option<Target> {
        self.uses.get(&span).copied()
    }

    /// the vertices, each one after the ones it uses, in source order where
    /// it does not matter; with a cycle, in source order, and its error
    /// (505)
    pub fn order(&self) -> Partial<Vec<usize>, Cycle> {
        let (mut path, mut order) = (Vec::new(), Vec::new());
        for v in 0..self.vertices.len() {
            if let Err(cycle) = self.visit(v, &mut path, &mut order) {
                let names = cycle.iter().map(|&v| self.vertices[v].def.name());
                let source = (0..self.vertices.len()).collect();
                return Partial::ok(source).with_error(Cycle::new(names.collect()));
            }
        }
        Partial::ok(order)
    }

    /// `v` added to `order` after the vertices it uses; `path`, the vertices
    /// being visited, gives a cycle: its vertices, each one using the next,
    /// the last one the first
    // shortcut: `contains` on vectors is quadratic, a set if files grow large
    fn visit(
        &self,
        v: usize,
        path: &mut Vec<usize>,
        order: &mut Vec<usize>,
    ) -> Result<(), Vec<usize>> {
        if order.contains(&v) {
            return Ok(());
        }
        if let Some(start) = path.iter().position(|&p| p == v) {
            return Err(path[start..].to_vec());
        }
        path.push(v);
        for &to in &self.edges[v] {
            self.visit(to, path, order)?;
        }
        path.pop();
        order.push(v);
        Ok(())
    }
}

/// a graph being built: the names of the file in scope, by vertex
struct Builder<'a, 'e> {
    env: &'e Env,
    graph: Graph<'a>,
    scope: HashMap<&'a str, usize>,
    errors: Vec<Error>,
}

impl<'a> Builder<'a, '_> {
    /// a file of code (and its `main`, no vertex): every name in scope before the uses, a second one of
    /// a name an error and no vertex
    fn code(&mut self, defs: &'a [sir::Definition], main: Option<&'a sir::definition::Main>) {
        for (command, def) in defs.iter().enumerate() {
            let name = Def::of(def).name();
            if self.scope.contains_key(name.value.as_str()) {
                self.errors
                    .push(DefinedTwice::new(&name.value, name.span).into());
                self.graph.vertex_of.push(None);
                continue;
            }
            let v = self.vertex(command, def);
            self.scope.insert(&name.value, v);
        }
        for (command, def) in defs.iter().enumerate() {
            self.definition(command, def);
        }
        if let Some(main) = main {
            self.ty(&main.ty, None);
            self.expr(&main.body, None);
        }
    }

    /// a sandbox: each name in scope after the uses of its definition, a
    /// second one shadowing the first
    fn sandbox(&mut self, cmds: &'a [sir::Command]) {
        for (command, cmd) in cmds.iter().enumerate() {
            match cmd {
                sir::Command::Definition(def) => {
                    self.vertex(command, def);
                }
                sir::Command::Eval(_) | sir::Command::TypeOf(_) | sir::Command::Help(_) => {
                    self.graph.vertex_of.push(None)
                }
            }
        }
        for (command, cmd) in cmds.iter().enumerate() {
            self.command(command, cmd);
            if let Some(v) = self.graph.vertex_of[command] {
                let name = self.graph.vertices[v].def.name();
                self.scope.insert(&name.value, v);
            }
        }
    }

    /// a new vertex for `def`, the command `command`
    fn vertex(&mut self, command: usize, def: &'a sir::Definition) -> usize {
        let v = self.graph.vertices.len();
        self.graph.vertex_of.push(Some(v));
        self.graph.vertices.push(Vertex {
            command,
            def: Def::of(def),
        });
        self.graph.edges.push(Vec::new());
        v
    }

    /// the uses of the definition `def`, the command `command`, edges of its
    /// vertex; none if it is not one
    fn definition(&mut self, command: usize, def: &'a sir::Definition) {
        let Some(v) = self.graph.vertex_of[command] else {
            return;
        };
        match def {
            sir::Definition::Expression(def) => {
                if let Some(ty) = &def.ty {
                    self.ty(ty, Some(v));
                }
                self.expr(&def.body, Some(v));
            }
            sir::Definition::Type(def) => self.ty(&def.ty, Some(v)),
        }
    }

    /// the uses of the command `command`, `cmd`, of a sandbox
    fn command(&mut self, command: usize, cmd: &'a sir::Command) {
        match cmd {
            sir::Command::Definition(def) => self.definition(command, def),
            sir::Command::Eval(expr) | sir::Command::TypeOf(expr) => self.expr(expr, None),
            sir::Command::Help(var) => match self.lookup(&var.value) {
                Some(target) => {
                    self.graph.uses.insert(var.span, target);
                }
                None => {
                    let err = NotFound::new(&var.value, Expected::Any, var.span, LEFT_OUT_COMMAND);
                    self.errors.push(err.into());
                }
            },
        }
    }

    /// the uses of `expr`, edges of the vertex `from` if any
    fn expr(&mut self, expr: &'a sir::Expression, from: Option<usize>) {
        match expr {
            sir::Expression::Variable(var) => self.used(var, Expected::Expression, from),
            sir::Expression::Constant(_) => {}
            sir::Expression::Typed { expr, ty } => {
                self.expr(expr, from);
                self.ty(ty, from);
            }
        }
    }

    /// the use of `ty`, as `expr`
    fn ty(&mut self, ty: &'a sir::Type, from: Option<usize>) {
        if let sir::Type::Variable(var) = ty {
            self.used(var, Expected::Type, from);
        }
    }

    /// the use of `var`, `expected` there: its target, an edge from `from`
    /// to it if it is a vertex; or its error
    fn used(&mut self, var: &sir::Node<String>, expected: Expected, from: Option<usize>) {
        let (name, span) = (&var.value, var.span);
        let Some(target) = self.lookup(name) else {
            let err = NotFound::new(name, expected, span, REPLACED);
            return self.errors.push(err.into());
        };
        let is_type = match target {
            Target::Vertex(v) => matches!(self.graph.vertices[v].def, Def::Type(_)),
            Target::Previous(def) => matches!(def, kir::DefId::Type(_)),
        };
        let err = match (expected, is_type) {
            (Expected::Expression, true) => Some(WrongKind::type_used_as_expression(name, span)),
            (Expected::Type, false) => Some(WrongKind::expression_used_as_type(name, span)),
            _ => None,
        };
        if let Some(err) = err {
            return self.errors.push(err.into());
        }
        self.graph.uses.insert(span, target);
        if let (Some(from), Target::Vertex(to)) = (from, target) {
            let edges = &mut self.graph.edges[from];
            if !edges.contains(&to) {
                edges.push(to);
            }
        }
    }

    /// what `name` refers to: a definition of the file in scope, else of a
    /// previous module
    fn lookup(&self, name: &str) -> Option<Target> {
        (self.scope.get(name).map(|&v| Target::Vertex(v)))
            .or_else(|| self.env.get(name).map(Target::Previous))
    }
}
