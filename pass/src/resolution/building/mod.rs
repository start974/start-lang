//! The `kir` of a file built from its dependency graph: its definitions
//! declared in the order of the graph (the kir gives their ids in it), then
//! its commands in source order, each use the id of its target.

mod builder;

use self::builder::Builder;
use super::env::Env;
use super::graph::{Def, Graph};
use ir::kir::{self, DocumentedStore as _, ExprStore as _, TypeStore as _};
use ir::sir;

// ============================================================================
// Scope
// ============================================================================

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

// ============================================================================
// Module
// ============================================================================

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
        sir::Content::Code(code) => {
            for (command, def) in code.definitions.iter().enumerate() {
                builder.definition(command, def, &mut module);
            }
            if let Some(main) = &code.main {
                builder.main(main, &mut module);
            }
        }
        sir::Content::Sandbox(sandbox) => {
            for (command, cmd) in sandbox.commands.iter().enumerate() {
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
fn def_name(def: &sir::definition::Expression) -> &sir::Node<String> {
    let sir::Pattern::Variable(name) = &def.pattern;
    name
}
