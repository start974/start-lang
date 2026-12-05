//! The implementations of `Resolving`: a file gives its module, a literal its
//! `kir` literal.

use super::building;
use super::{Env, Error, Graph, Resolving};
use diagnostic::Partial;
use ir::{kir, sir};
use num_bigint::BigInt;

// ============================================================================
// File
// ============================================================================

/// the module of the file, the next one of `env`, its names in the scope of
/// its kind; even with errors, every error
impl Resolving for sir::File {
    type Output = kir::Module;

    fn resolve(&self, env: &Env) -> Partial<kir::Module, Error> {
        Graph::new(self, env).and_then(|graph| {
            (graph.order()).map(|order| building::module(self, &graph, order, env))
        })
    }
}

// ============================================================================
// Literal
// ============================================================================

/// an integer: with a suffix, of its type (the `lowering` checked that it
/// fits: one that does not stays as it is, its error is reported); without
/// one it has no type yet, found by the inference. No name to resolve, no error
impl Resolving for sir::Number {
    type Output = kir::Literal;

    fn resolve(&self, _env: &Env) -> Partial<kir::Literal, Error> {
        // `kir` holds its numbers signed
        let value = BigInt::from(self.value.clone());
        Partial::ok(match self.suffix {
            Some(ty) => kir::Literal::number(&value, ty).unwrap_or(kir::Literal::Number(value)),
            None => value.into(),
        })
    }
}

/// a decimal number: with a suffix, of its type; one that is infinite in it
/// stays as it is, the inference reports it; without a suffix it has no type
/// yet. No name to resolve, no error
impl Resolving for sir::Decimal {
    type Output = kir::Literal;

    fn resolve(&self, _env: &Env) -> Partial<kir::Literal, Error> {
        Partial::ok(match self.suffix {
            Some(ty) => kir::Literal::decimal(&self.value, ty)
                .unwrap_or_else(|| kir::Literal::Decimal(self.value.clone())),
            None => self.value.clone().into(),
        })
    }
}

/// the literal: it has no name to resolve
impl Resolving for sir::Literal {
    type Output = kir::Literal;

    fn resolve(&self, env: &Env) -> Partial<kir::Literal, Error> {
        match self {
            sir::Literal::Bool(b) => Partial::ok(kir::Literal::Bool(*b)),
            sir::Literal::Character(c) => Partial::ok(kir::Literal::Character(*c)),
            sir::Literal::Number(n) => n.resolve(env),
            sir::Literal::Decimal(d) => d.resolve(env),
        }
    }
}
