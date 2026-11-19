//! The dependency graph of a module, in dot (`--debug dependencies`).

use crate::kir::printer::{Ann, Pretty};
use crate::kir::{DefId, Module, Named as _, reference};
use pretty::RcDoc;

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

/// plain text, without annotation: dot reads it
impl Pretty for Dependencies<'_> {
    type Ann = Ann;

    fn pretty(&self) -> RcDoc<'_, Ann> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin::BuiltinType;
    use crate::kir::printer::{Plain, Printer as _};
    use crate::kir::{
        AnyScope, Constant, ExprStore as _, Expression, ModuleId, Node, Type, TypeStore as _,
    };
    use crate::location::{SourceId, Span};

    fn node<T>(value: T) -> Node<T> {
        Node {
            value,
            span: Span::default(),
        }
    }

    #[test]
    fn dependencies_in_dot() {
        let mut m = Module::new(ModuleId(0), SourceId::File("m".into()));
        let t = m.declare_type(node("T".to_string()));
        m.define_type(t, Type::builtin(node(BuiltinType::Bool)));
        // an expression of the same name and item as the type
        let a = m.declare_expr(node("T".to_string()));
        let b = m.declare_expr(node("b".to_string()));
        let yes = Expression::constant(Constant::Bool(node(true)));
        m.define_expr(
            a,
            Expression::typed(yes, Type::variable(&AnyScope, node(t))),
        );
        m.define_expr(b, Expression::variable(&AnyScope, node(a)));
        assert_eq!(
            Plain.to_string(&Dependencies(&m)),
            "digraph \"m\" {\n  \
               \"t0.0\" [label=\"T@0.0\", color=green];\n  \
               \"e0.0\" [label=\"T@0.0\", color=blue];\n  \
               \"e0.1\" [label=\"b@0.1\", color=blue];\n  \
               \"e0.0\" -> \"t0.0\";\n  \
               \"e0.1\" -> \"e0.0\";\n\
             }"
        );
    }
}
