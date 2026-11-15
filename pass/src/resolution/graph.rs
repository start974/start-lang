//! The dependency graph of a file, on its `sir`: a vertex per definition of
//! the file, the target of each use of a name, an edge from a definition to
//! each definition of the file it uses.

use super::env::Env;
use super::error::{self, Expected, LEFT_OUT_COMMAND, LEFT_OUT_DEF, REPLACED};
use errors::{Error, Message, Partial};
use ir::kir;
use ir::location::Span;
use ir::sir;
use std::collections::HashMap;

/// the scope of a name of the file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// the definition of the file of that name, wherever it is, else the
    /// last one of a previous module; a name is defined once in the file
    /// (`.scod`)
    Forward,
    /// the last definition of that name before the use, in the file or a
    /// previous module (`.snbx`, the TUI)
    Shadowed,
}

/// a definition of the file
#[derive(Debug, Clone, Copy)]
pub enum Def<'a> {
    Expr(&'a sir::ExpressionDefinition),
    Type(&'a sir::TypeDefinition),
}

impl<'a> Def<'a> {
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
    /// the definitions, in source order; a second one of a name (`Forward`)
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
    /// the graph of `file`, its names in the scope of `mode`, after the
    /// modules of `env`; with the errors of the names: not found (301), of
    /// the wrong kind (303), defined twice (304, `Forward`)
    pub fn new(file: &'a sir::File, mode: Mode, env: &Env) -> Partial<Self> {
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
        builder.vertices(file, mode);
        for (command, cmd) in file.commands.iter().enumerate() {
            builder.command(command, cmd, mode);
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
    /// (305)
    pub fn order(&self) -> Partial<Vec<usize>> {
        let (mut path, mut order) = (Vec::new(), Vec::new());
        for v in 0..self.vertices.len() {
            if let Err(cycle) = self.visit(v, &mut path, &mut order) {
                let names = cycle.iter().map(|&v| self.vertices[v].def.name());
                let source = (0..self.vertices.len()).collect();
                return Partial::ok(source).with_error(error::cycle(names.collect()));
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
    /// a vertex per definition of `file`; in `Forward`, each name in scope
    /// now, a second one of a name an error and no vertex
    fn vertices(&mut self, file: &'a sir::File, mode: Mode) {
        for (command, cmd) in file.commands.iter().enumerate() {
            self.graph.vertex_of.push(None);
            let def = match &cmd.kind {
                sir::CommandKind::ExpressionDefinition(def) => Def::Expr(def),
                sir::CommandKind::TypeDefinition(def) => Def::Type(def),
                _ => continue,
            };
            let name = def.name();
            if mode == Mode::Forward && self.scope.contains_key(name.value.as_str()) {
                let err = error::defined_twice(&name.value, name.span);
                self.errors.push(recovered(err, LEFT_OUT_DEF));
                continue;
            }
            let v = self.graph.vertices.len();
            self.graph.vertex_of[command] = Some(v);
            self.graph.vertices.push(Vertex { command, def });
            self.graph.edges.push(Vec::new());
            if mode == Mode::Forward {
                self.scope.insert(&name.value, v);
            }
        }
    }

    /// the uses of the command `command`, as the vertex it is or not; in
    /// `Shadowed`, its name in scope after them
    fn command(&mut self, command: usize, cmd: &'a sir::Command, mode: Mode) {
        let vertex = self.graph.vertex_of[command];
        match &cmd.kind {
            sir::CommandKind::ExpressionDefinition(def) => {
                if let Some(v) = vertex {
                    if let Some(ty) = &def.ty {
                        self.ty(ty, Some(v));
                    }
                    self.expr(&def.body, Some(v));
                }
            }
            sir::CommandKind::TypeDefinition(def) => {
                if let Some(v) = vertex {
                    self.ty(&def.ty, Some(v));
                }
            }
            sir::CommandKind::Eval(expr) | sir::CommandKind::TypeOf(expr) => self.expr(expr, None),
            sir::CommandKind::Help(var) => match self.lookup(&var.value) {
                Some(target) => {
                    self.graph.uses.insert(var.span, target);
                }
                None => {
                    let err = error::variable_not_found(&var.value, Expected::Any, var.span);
                    self.errors.push(recovered(err, LEFT_OUT_COMMAND));
                }
            },
        }
        if let (Mode::Shadowed, Some(v)) = (mode, vertex) {
            let name = self.graph.vertices[v].def.name();
            self.scope.insert(&name.value, v);
        }
    }

    /// the uses of `expr`, edges of the vertex `from` if any
    fn expr(&mut self, expr: &'a sir::Expression, from: Option<usize>) {
        match &expr.kind {
            sir::ExpressionKind::Variable(var) => self.used(var, Expected::Expression, from),
            sir::ExpressionKind::Constant(_) => {}
            sir::ExpressionKind::Typed { expr, ty } => {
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
            let err = error::variable_not_found(name, expected, span);
            return self.errors.push(recovered(err, REPLACED));
        };
        let is_type = match target {
            Target::Vertex(v) => matches!(self.graph.vertices[v].def, Def::Type(_)),
            Target::Previous(def) => matches!(def, kir::DefId::Type(_)),
        };
        let err = match (expected, is_type) {
            (Expected::Expression, true) => Some(error::type_used_as_expression(name, span)),
            (Expected::Type, false) => Some(error::expression_used_as_type(name, span)),
            _ => None,
        };
        if let Some(err) = err {
            return self.errors.push(recovered(err, REPLACED));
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

/// `err`, with `recovery`: what is done with it
fn recovered(err: Error, recovery: &str) -> Error {
    err.with_recovery(Message::text(recovery))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Lexing as _;
    use crate::lowering::Lowering as _;
    use crate::parsing::Parsing as _;
    use ir::kir::{ExprStore as _, TypeStore as _};
    use ir::location::{SourceId, Spanned as _};

    /// `src` lexed, parsed and lowered
    fn file(src: &str) -> sir::File {
        src.lex(SourceId::File("m.st".into()))
            .and_then(|tokens| tokens.parse())
            .into_result()
            .map(|pir| pir.lower())
            .unwrap_or_else(|_| panic!("lexing or parsing error in {src}"))
    }

    /// the edges of each vertex of `graph`, by name
    fn edges<'a>(graph: &Graph<'a>) -> Vec<(&'a str, Vec<&'a str>)> {
        let name = |v: usize| graph.vertices()[v].def.name().value.as_str();
        (0..graph.vertices().len())
            .map(|v| (name(v), graph.edges(v).iter().map(|&to| name(to)).collect()))
            .collect()
    }

    /// the codes of the errors of `graph`
    fn codes<T>(graph: &Partial<T>) -> Vec<i32> {
        (&graph.errors).into_iter().map(Error::code).collect()
    }

    /// the target of the use at `start..end`
    fn target(graph: &Graph<'_>, start: usize, end: usize) -> Option<Target> {
        graph.target(Span::new(start, end))
    }

    #[test]
    fn forward_a_use_before_its_definition() {
        let sir = file("Def a : T := b.\nDef b := 1.\nType T := nat.\nEval a.");
        let graph = Graph::new(&sir, Mode::Forward, &Env::default());
        assert_eq!(codes(&graph), []);
        let graph = graph.value;
        assert_eq!(
            edges(&graph),
            [("a", vec!["T", "b"]), ("b", vec![]), ("T", vec![])]
        );
        // `b` in `a`, `a` in the `Eval`: not a vertex, no edge
        assert_eq!(target(&graph, 13, 14), Some(Target::Vertex(1)));
        assert_eq!(target(&graph, 48, 49), Some(Target::Vertex(0)));
        assert_eq!(graph.vertices()[2].command, 2);
    }

    #[test]
    fn forward_a_cycle_and_itself() {
        let sir = file("Def a := b.\nDef b := a.\nDef c := (c : nat).");
        let graph = Graph::new(&sir, Mode::Forward, &Env::default()).value;
        assert_eq!(
            edges(&graph),
            [("a", vec!["b"]), ("b", vec!["a"]), ("c", vec!["c"])]
        );
    }

    /// the names of the vertices of `src` in order, with the error codes
    fn order(src: &str, mode: Mode) -> (Vec<String>, Vec<i32>) {
        let sir = file(src);
        let graph = Graph::new(&sir, mode, &Env::default()).value;
        let order = graph.order();
        let names = (order.value.iter())
            .map(|&v| graph.vertices()[v].def.name().value.clone())
            .collect();
        (names, codes(&order))
    }

    #[test]
    fn order_after_the_uses_else_in_source_order() {
        let (names, codes) = order(
            "Def a : T := b.\nEval a.\nDef c := 1.\nDef b := 1.\nType T := nat.",
            Mode::Forward,
        );
        assert_eq!((names, codes), (strings(&["T", "b", "a", "c"]), vec![]));
        // in `Shadowed`, the source order
        let (names, _) = order("Def a := 1.\nDef a := a.\nDef b := a.", Mode::Shadowed);
        assert_eq!(names, strings(&["a", "a", "b"]));
    }

    #[test]
    fn a_cycle_in_source_order_with_its_error() {
        assert_eq!(order("Def a := b.\nDef b := a.", Mode::Forward).1, [305]);
        let types = "Def a : T := 1.\nType T := U.\nType U := T.";
        assert_eq!(order(types, Mode::Forward).1, [305]);
        let (names, codes) = order("Def a := (a : nat).", Mode::Forward);
        assert_eq!((names, codes), (strings(&["a"]), vec![305]));
        // the cycle `a → b → a`, reported on `a`, not on `c`
        let sir = file("Def c := a.\nDef a := b.\nDef b := a.");
        let order = Graph::new(&sir, Mode::Forward, &Env::default())
            .value
            .order();
        assert_eq!(order.value, [0, 1, 2]);
        let error = order.errors.into_iter().next().expect("the cycle");
        assert_eq!(error.span(), Span::new(16, 17));
        let text = format!("{error:?}");
        assert!(text.contains("each one uses the next"), "{text}");
    }

    fn strings(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn forward_a_name_defined_once() {
        // the second `a` is not a vertex: every use is of the first one
        let sir = file("Def a := 1.\nDef a := 2.\nEval a.");
        let graph = Graph::new(&sir, Mode::Forward, &Env::default());
        assert_eq!(codes(&graph), [304]);
        assert_eq!(edges(&graph.value), [("a", vec![])]);
        assert_eq!(target(&graph.value, 29, 30), Some(Target::Vertex(0)));
        // whatever its kind
        let sir = file("Def a := 1.\nType a := nat.");
        assert_eq!(
            codes(&Graph::new(&sir, Mode::Forward, &Env::default())),
            [304]
        );
    }

    #[test]
    fn shadowed_the_last_definition_before() {
        // the second `a` uses the first; `b` the second
        let sir = file("Def a := 1.\nDef a := a.\nDef b := a.");
        let graph = Graph::new(&sir, Mode::Shadowed, &Env::default());
        assert_eq!(codes(&graph), []);
        assert_eq!(
            edges(&graph.value),
            [("a", vec![]), ("a", vec!["a"]), ("b", vec!["a"])]
        );
        assert_eq!(target(&graph.value, 21, 22), Some(Target::Vertex(0)));
        assert_eq!(target(&graph.value, 33, 34), Some(Target::Vertex(1)));
        // a use before the definition: not found
        let sir = file("Def a := b.\nDef b := 1.");
        assert_eq!(
            codes(&Graph::new(&sir, Mode::Shadowed, &Env::default())),
            [301]
        );
    }

    #[test]
    fn a_previous_module_shadowed_by_the_file() {
        let mut previous = kir::Module::new(kir::ModuleId(0), SourceId::Tui(1));
        let name = |value: &str| sir::Node {
            value: value.to_string(),
            span: Span::default(),
        };
        let p = previous.declare_expr(name("p"));
        previous.define_expr(p, kir::Expression::error(Span::default()));
        let t = previous.declare_type(name("a"));
        previous.define_type(t, kir::Type::error(Span::default()));
        previous.command(kir::Command::define_expr(&previous, p));
        previous.command(kir::Command::define_type(&previous, t));
        previous.define();
        let mut env = Env::default();
        env.keep(previous);
        // `p` of the previous module, no edge; `a` of the file in `Forward`
        let sir = file("Eval a.\nDef b := p.\nDef a := 1.");
        let graph = Graph::new(&sir, Mode::Forward, &env);
        assert_eq!(codes(&graph), []);
        assert_eq!(edges(&graph.value), [("b", vec![]), ("a", vec![])]);
        let p = kir::DefId::Expr(p);
        assert_eq!(target(&graph.value, 17, 18), Some(Target::Previous(p)));
        // the type `a` of the previous module in `Shadowed`: a wrong kind
        let graph = Graph::new(&sir, Mode::Shadowed, &env);
        assert_eq!(codes(&graph), [303]);
        assert_eq!(target(&graph.value, 5, 6), None);
    }

    #[test]
    fn errors_of_the_names() {
        let sir = file("Type T := nat.\nDef a : a := T.\nEval x.\nHelp y.\nHelp T.");
        let graph = Graph::new(&sir, Mode::Forward, &Env::default());
        assert_eq!(codes(&graph), [303, 303, 301, 301]);
        // a help of either kind
        assert_eq!(target(&graph.value, 52, 53), Some(Target::Vertex(0)));
    }
}
