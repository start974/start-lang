//! The graph of a file being built: the names in scope, the uses and their targets.

use super::{Def, Graph, Target, Vertex};
use crate::resolution::env::Env;
use crate::resolution::error::{
    DefinedTwice, Error, Expected, LEFT_OUT_COMMAND, NotFound, REPLACED, WrongKind,
};
use ir::kir;
use ir::sir;
use std::collections::HashMap;

// ============================================================================
// Builder
// ============================================================================

/// a graph being built: the names of the file in scope, by vertex
pub(super) struct Builder<'a, 'e> {
    pub(super) env: &'e Env,
    pub(super) graph: Graph<'a>,
    pub(super) scope: HashMap<&'a str, usize>,
    pub(super) errors: Vec<Error>,
}

impl<'a> Builder<'a, '_> {
    /// a file of code (and its `main`, no vertex): every name in scope before the uses, a second one of
    /// a name an error and no vertex
    pub(super) fn code(
        &mut self,
        defs: &'a [sir::Definition],
        main: Option<&'a sir::definition::Main>,
    ) {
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
    pub(super) fn sandbox(&mut self, cmds: &'a [sir::Command]) {
        for (command, cmd) in cmds.iter().enumerate() {
            match cmd {
                sir::Command::Definition(def) => {
                    self.vertex(command, def);
                }
                sir::Command::Query(_) => self.graph.vertex_of.push(None),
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
            sir::Command::Query(sir::Query::Eval(expr) | sir::Query::TypeOf(expr)) => {
                self.expr(expr, None)
            }
            sir::Command::Query(sir::Query::Help(var)) => match self.lookup(&var.value) {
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
            sir::Expression::Literal(_) => {}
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
