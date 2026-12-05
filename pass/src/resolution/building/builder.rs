//! The commands of a file built into its module: each use the id of its target.

use super::Scope;
use crate::resolution::Resolving as _;
use crate::resolution::env::Env;
use crate::resolution::graph::{Graph, Target};
use ir::kir::{self, DocumentedStore as _, ExprStore as _, TypeStore as _};
use ir::location::{Spanned as _, SpannedSet as _};
use ir::sir;

// ============================================================================
// Builder
// ============================================================================

/// the graph of a file, and the id of each of its vertices
pub(super) struct Builder<'a, 'g> {
    pub(super) graph: &'g Graph<'a>,
    pub(super) ids: Vec<Option<kir::DefId>>,
    pub(super) env: &'g Env,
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
    pub(super) fn definition(
        &self,
        command: usize,
        def: &sir::Definition,
        module: &mut kir::Module,
    ) {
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

    /// `main`, the last command of the module: the definition of the name
    /// `main`, of the type as written, not in the scope of the file
    pub(super) fn main(&self, main: &sir::definition::Main, module: &mut kir::Module) {
        let name = sir::Node {
            value: "main".to_string(),
            span: main.span,
        };
        let id = module.declare_expr(name);
        module.set_main(id);
        if let Some(doc) = &main.doc {
            module.set_doc_of(id, doc.clone());
        }
        module.command(kir::Command::define_expr(module, id));
        let ty = self.ty(&main.ty, module);
        module.type_expr(id, ty);
        let body = self.expr(&main.body, module);
        module.define_expr(id, body);
    }

    /// the command `command`, `cmd`, of a sandbox, placed in `module`
    pub(super) fn command(&self, command: usize, cmd: &sir::Command, module: &mut kir::Module) {
        let built = match cmd {
            sir::Command::Definition(def) => return self.definition(command, def, module),
            sir::Command::Query(sir::Query::Eval(expr)) => {
                let id = self.fresh(expr, module);
                kir::Command::eval(module, id)
            }
            sir::Command::Query(sir::Query::TypeOf(expr)) => {
                let id = self.fresh(expr, module);
                kir::Command::type_of(module, id)
            }
            sir::Command::Query(sir::Query::Help(var)) => self.help(var, cmd, module),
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
            // a literal has no error
            sir::Expression::Literal(c) => {
                kir::Expression::literal(c.clone().map(|c| c.resolve(self.env).get()))
            }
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
