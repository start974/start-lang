//! The dependency graph of a file, on its `sir`: a vertex per definition of
//! the file, the target of each use of a name, an edge from a definition to
//! each definition of the file it uses.

mod builder;

use self::builder::Builder;
use super::env::Env;
use super::error::{Cycle, Error};
use diagnostic::Partial;
use ir::kir;
use ir::location::Span;
use ir::sir;
use std::collections::HashMap;

// ============================================================================
// Definitions
// ============================================================================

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

// ============================================================================
// Graph
// ============================================================================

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
