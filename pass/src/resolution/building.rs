//! The `kir` of a file built from its dependency graph: its definitions
//! declared in the order of the graph (the kir gives their ids in it), then
//! its commands in source order, each use the id of its target.

use super::env::Env;
use super::graph::{Def, Graph, Target};
use ir::kir::{self, DocumentedStore as _, ExprStore as _, TypeStore as _};
use ir::location::{Spanned as _, SpannedSet as _};
use ir::sir;
use num_bigint::BigInt;

/// the scope of a use: the module being built, and the modules of the env
struct Scope<'a> {
    module: &'a kir::Module,
    env: &'a Env,
}

impl kir::Scope<kir::ExprId> for Scope<'_> {
    fn has(&self, id: kir::ExprId) -> bool {
        self.module.has(id) || self.env.has(id)
    }
}

impl kir::Scope<kir::TypeId> for Scope<'_> {
    fn has(&self, id: kir::TypeId) -> bool {
        self.module.has(id) || self.env.has(id)
    }
}

/// the module of `file`, the next one of `env`: the vertices of `graph`
/// declared in `order`, then the commands of `file`; a use without target
/// (its error reported) is an error node, a definition not a vertex (504),
/// a `Help` without target is left out
pub(super) fn module(
    file: &sir::File,
    graph: &Graph<'_>,
    order: Vec<usize>,
    env: &Env,
) -> kir::Module {
    let id = kir::ModuleId(env.count());
    let mut module = kir::Module::new(id, file.source.clone());
    if let Some(doc) = &file.module_doc {
        module.set_doc_of(id, doc.clone());
    }
    let mut ids = vec![None; graph.vertices().len()];
    for v in order {
        ids[v] = Some(declare(graph.vertices()[v].def, &mut module));
    }
    let builder = Builder { graph, ids, env };
    match &file.content {
        sir::Content::Code(defs) => {
            for (command, def) in defs.iter().enumerate() {
                builder.definition(command, def, &mut module);
            }
        }
        sir::Content::Sandbox(cmds) => {
            for (command, cmd) in cmds.iter().enumerate() {
                builder.command(command, cmd, &mut module);
            }
        }
    }
    module.define();
    module
}

/// `def` declared in `module`, with its documentation
fn declare(def: Def<'_>, module: &mut kir::Module) -> kir::DefId {
    match def {
        Def::Expr(def) => {
            let id = module.declare_expr(def_name(def).clone());
            if let Some(doc) = &def.doc {
                module.set_doc_of(id, doc.clone());
            }
            kir::DefId::Expr(id)
        }
        Def::Type(def) => {
            let id = module.declare_type(def.name.clone());
            if let Some(doc) = &def.doc {
                module.set_doc_of(id, doc.clone());
            }
            kir::DefId::Type(id)
        }
    }
}

/// the name `def` defines
fn def_name(def: &sir::ExpressionDefinition) -> &sir::Node<String> {
    let sir::Pattern::Variable(name) = &def.pattern;
    name
}

/// the graph of a file, and the id of each of its vertices
struct Builder<'a, 'g> {
    graph: &'g Graph<'a>,
    ids: Vec<Option<kir::DefId>>,
    env: &'g Env,
}

impl Builder<'_, '_> {
    /// the id of the vertex `v`, declared
    fn id(&self, v: usize) -> kir::DefId {
        self.ids[v].expect("a vertex declared")
    }

    /// what the use at `span` refers to, none if it has an error
    fn target(&self, span: ir::location::Span) -> Option<kir::DefId> {
        match self.graph.target(span)? {
            Target::Vertex(v) => Some(self.id(v)),
            Target::Previous(def) => Some(def),
        }
    }

    /// the definition `def`, the command `command`, placed in `module`
    fn definition(&self, command: usize, def: &sir::Definition, module: &mut kir::Module) {
        let vertex = self.graph.vertex(command);
        match (def, vertex.map(|v| self.id(v))) {
            (sir::Definition::Expression(def), Some(kir::DefId::Expr(id))) => {
                module.command(kir::Command::define_expr(module, id));
                if let Some(ty) = &def.ty {
                    let ty = self.ty(ty, module);
                    module.type_expr(id, ty);
                }
                let body = self.expr(&def.body, module);
                module.define_expr(id, body);
            }
            (sir::Definition::Type(def), Some(kir::DefId::Type(id))) => {
                module.command(kir::Command::define_type(module, id));
                let ty = self.ty(&def.ty, module);
                module.define_type(id, ty);
            }
            // not a vertex: its name defined twice
            _ => module.command(kir::Command::left_out(sir::Command::Definition(
                def.clone(),
            ))),
        }
    }

    /// the command `command`, `cmd`, of a sandbox, placed in `module`
    fn command(&self, command: usize, cmd: &sir::Command, module: &mut kir::Module) {
        let built = match cmd {
            sir::Command::Definition(def) => return self.definition(command, def, module),
            sir::Command::Eval(expr) => {
                let id = self.fresh(expr, module);
                kir::Command::eval(module, id)
            }
            sir::Command::TypeOf(expr) => {
                let id = self.fresh(expr, module);
                kir::Command::type_of(module, id)
            }
            sir::Command::Help(var) => self.help(var, cmd, module),
        };
        module.command(built);
    }

    /// `expr`, the body of a new definition of `module`, of a fresh name
    fn fresh(&self, expr: &sir::Expression, module: &mut kir::Module) -> kir::ExprId {
        let body = self.expr(expr, module);
        let id = module.declare_expr(kir::Name::fresh().with_span(expr.span()));
        module.define_expr(id, body);
        id
    }

    /// `help var`, of either kind; left out without target
    fn help(
        &self,
        var: &sir::Node<String>,
        cmd: &sir::Command,
        module: &kir::Module,
    ) -> kir::Command {
        let scope = Scope {
            module,
            env: self.env,
        };
        match self.target(var.span) {
            Some(kir::DefId::Expr(id)) => kir::Command::help_expr(&scope, node(id, var)),
            Some(kir::DefId::Type(id)) => kir::Command::help_type(&scope, node(id, var)),
            None => kir::Command::left_out(cmd.clone()),
        }
    }

    /// `expr`, each use the id of its target
    fn expr(&self, expr: &sir::Expression, module: &kir::Module) -> kir::Expression {
        match expr {
            sir::Expression::Variable(var) => match self.target(var.span) {
                Some(kir::DefId::Expr(id)) => {
                    let scope = Scope {
                        module,
                        env: self.env,
                    };
                    kir::Expression::variable(&scope, node(id, var))
                }
                _ => kir::Expression::error(var.span),
            },
            sir::Expression::Constant(c) => kir::Expression::constant(c.clone().map(constant)),
            sir::Expression::Typed { expr, ty } => {
                kir::Expression::typed(self.expr(expr, module), self.ty(ty, module))
            }
        }
    }

    /// as `expr`, for a type
    fn ty(&self, ty: &sir::Type, module: &kir::Module) -> kir::Type {
        match ty {
            sir::Type::Builtin(b) => kir::Type::builtin(b.clone()),
            sir::Type::Variable(var) => match self.target(var.span) {
                Some(kir::DefId::Type(id)) => {
                    let scope = Scope {
                        module,
                        env: self.env,
                    };
                    kir::Type::variable(&scope, node(id, var))
                }
                _ => kir::Type::error(var.span),
            },
        }
    }
}

/// a use of `id`, at the place of `var`
fn node<Id>(id: Id, var: &sir::Node<String>) -> kir::Node<Id> {
    kir::Node {
        value: id,
        span: var.span,
    }
}

/// the constant `constant`: it has no name to resolve; a number with a suffix
/// is an integer of its type (the `lowering` checked that it fits), without one
/// it has no type yet, found by the inference
fn constant(constant: sir::Constant) -> kir::Constant {
    match constant {
        sir::Constant::Bool(b) => kir::Constant::Bool(b),
        // the `lowering` checked that it fits: a number that does not stays as
        // it is, its error is reported
        // `kir` holds its numbers signed
        sir::Constant::Number(sir::Number {
            value,
            suffix: Some(ty),
        }) => {
            let value = BigInt::from(value);
            kir::Constant::number(&value, ty).unwrap_or(kir::Constant::Number(value))
        }
        sir::Constant::Number(sir::Number {
            value,
            suffix: None,
        }) => BigInt::from(value).into(),
        sir::Constant::Decimal(_) => todo!("resolution: a decimal number"),
        sir::Constant::Character(c) => kir::Constant::Character(c),
    }
}
