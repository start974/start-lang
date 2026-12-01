//! The implementations of `Resolving`: a file gives its module, a constant its
//! `kir` constant.

use super::building;
use super::{Env, Error, Graph, Resolving};
use diagnostic::Partial;
use ir::{kir, sir};
use num_bigint::BigInt;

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

/// an integer: with a suffix, of its type (the `lowering` checked that it
/// fits: one that does not stays as it is, its error is reported); without
/// one it has no type yet, found by the inference. No name to resolve, no error
impl Resolving for sir::Number {
    type Output = kir::Constant;

    fn resolve(&self, _env: &Env) -> Partial<kir::Constant, Error> {
        // `kir` holds its numbers signed
        let value = BigInt::from(self.value.clone());
        Partial::ok(match self.suffix {
            Some(ty) => kir::Constant::number(&value, ty).unwrap_or(kir::Constant::Number(value)),
            None => value.into(),
        })
    }
}

/// a decimal number: with a suffix, of its type; one that is infinite in it
/// stays as it is, the inference reports it; without a suffix it has no type
/// yet. No name to resolve, no error
impl Resolving for sir::Decimal {
    type Output = kir::Constant;

    fn resolve(&self, _env: &Env) -> Partial<kir::Constant, Error> {
        Partial::ok(match self.suffix {
            Some(ty) => kir::Constant::decimal(&self.value, ty)
                .unwrap_or_else(|| kir::Constant::Decimal(self.value.clone())),
            None => self.value.clone().into(),
        })
    }
}

/// the constant: it has no name to resolve
impl Resolving for sir::Constant {
    type Output = kir::Constant;

    fn resolve(&self, env: &Env) -> Partial<kir::Constant, Error> {
        match self {
            sir::Constant::Bool(b) => Partial::ok(kir::Constant::Bool(*b)),
            sir::Constant::Character(c) => Partial::ok(kir::Constant::Character(*c)),
            sir::Constant::Number(n) => n.resolve(env),
            sir::Constant::Decimal(d) => d.resolve(env),
        }
    }
}
