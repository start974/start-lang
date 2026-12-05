//! `Lowering` of a query.

use crate::lowering::{Error, Lowering};
use diagnostic::Partial;
use ir::sir::Node;
use ir::{pir, sir};

// ============================================================================
// Query
// ============================================================================

/// the keyword dropped, its expression or its name kept
impl Lowering for pir::Query {
    type Output = sir::Query;

    fn lower(&self) -> Partial<sir::Query, Error> {
        match self {
            pir::Query::Eval { expr, .. } => expr.lower().map(sir::Query::Eval),
            pir::Query::Check { expr, .. } => expr.lower().map(sir::Query::TypeOf),
            pir::Query::Help { var, .. } => {
                let name = Node::from(var.as_ref()).map(String::from);
                Partial::ok(sir::Query::Help(name))
            }
        }
    }
}
