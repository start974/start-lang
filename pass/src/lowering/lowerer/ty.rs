//! `Lowering` of a type.

use crate::lowering::{Error, Lowering};
use diagnostic::Partial;
use ir::sir::Node;
use ir::{pir, sir};

// ============================================================================
// Type
// ============================================================================

/// a built-in type, or a use of a type by its name (not resolved)
impl Lowering for pir::Type {
    type Output = sir::Type;

    fn lower(&self) -> Partial<sir::Type, Error> {
        Partial::ok(ty(self))
    }
}

pub(super) fn ty(ty: &pir::Type) -> sir::Type {
    match ty {
        pir::Type::Builtin(b) => sir::Type::Builtin(b.into()),
        pir::Type::Variable(var) => sir::Type::Variable(Node::from(var).map(String::from)),
    }
}
