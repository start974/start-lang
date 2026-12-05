//! The dependency graph of a module, in dot (`--debug dependencies`).

use crate::kir::printer::Pretty;
use crate::kir::{DefId, Module, reference};
use crate::printer::DocBuilder;
use pretty::RcDoc;

// ============================================================================
// Dependencies
// ============================================================================

/// the dependency graph of a module, in dot: each definition (an expression
/// in blue, a type in green), then an edge from each one to each definition
/// of the module it uses (`Module::deps`)
pub struct Dependencies<'a>(pub &'a Module);

impl Dependencies<'_> {
    /// the dot id of `def` (`e0.1`, `t0.1`: an expression and a type may
    /// have the same name and item), its label (`a@0.1`) and its color
    fn vertex(&self, def: DefId) -> (String, String, &'static str) {
        match def {
            DefId::Expr(id) => (format!("\"e{id}\""), reference(self.0, id), "blue"),
            DefId::Type(id) => (format!("\"t{id}\""), reference(self.0, id), "green"),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

/// plain text, without annotation: dot reads it
impl<Builder, Aux> Pretty<Builder, Aux> for Dependencies<'_>
where
    Builder: DocBuilder<Aux>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        let module = self.0;
        let types = module.types().iter().map(|def| DefId::Type(def.id()));
        let exprs = module.exprs().iter().map(|def| DefId::Expr(def.id()));
        let defs: Vec<_> = types.chain(exprs).collect();
        let vertices = defs.iter().map(|&def| {
            let (id, label, color) = self.vertex(def);
            format!("  {id} [label=\"{label}\", color={color}];")
        });
        let edges = defs.iter().flat_map(|&def| {
            module
                .deps(def)
                .into_iter()
                .map(move |dep| format!("  {} -> {};", self.vertex(def).0, self.vertex(dep).0))
        });
        let lines = std::iter::once(format!("digraph \"{}\" {{", module.name()))
            .chain(vertices)
            .chain(edges)
            .chain(std::iter::once("}".to_string()));
        RcDoc::intersperse(lines.map(RcDoc::text), RcDoc::hardline())
    }
}
