//! `tir` → `lir`: the code to answer the `Eval`s of a module. Each defined
//! expression becomes a global, named by its id, in the order of the ids;
//! each `Eval` a value of `main`, in command order. Types and
//! spans are dropped. No state: a global of a previous module (an input of
//! the TUI) is named by its id too. No error: `tir` has none.

use ir::tir::Named as _;
use ir::{lir, tir};
use std::collections::HashSet;

/// `tir` → `lir`: `tir.generate()`
pub trait Generating {
    /// the code of the typed module: its globals, then its `main`
    fn generate(&self) -> lir::Module;
}

impl Generating for tir::Module {
    fn generate(&self) -> lir::Module {
        let defined: HashSet<_> = (self.commands().iter())
            .filter_map(|cmd| match cmd {
                tir::Command::DefineExpr(id) => Some(*id),
                _ => None,
            })
            .collect();
        // shortcut: the order of the ids, topological in source order (the
        // TUI, `run`) but not with a forward use; the ids of `tir` renamed
        // in topological order to come
        let globals = (self.exprs().iter())
            .filter(|def| defined.contains(&def.id()))
            .map(global)
            .collect();
        let main = (self.commands().iter())
            .filter_map(|cmd| match cmd {
                tir::Command::Eval(id) => Some(lir::Output {
                    id: *id,
                    expr: expression(self[*id].body()),
                }),
                _ => None,
            })
            .collect();
        lir::Module { globals, main }
    }
}

/// the constant, its type erased
fn constant(constant: &tir::Constant) -> lir::Constant {
    match constant {
        tir::Constant::Number(n) => lir::Constant::Nat(n.value.clone()),
        tir::Constant::Bool(b) => lir::Constant::Bool(b.value),
        tir::Constant::Character(c) => lir::Constant::Char(c.value),
    }
}

/// the expression: a use is of the global named by its id
fn expression(expr: &tir::Expression) -> lir::Expression {
    match expr {
        tir::Expression::Constant(c) => lir::Expression::Constant(constant(c)),
        tir::Expression::Variable(var, _) => lir::Expression::Global(var.value),
    }
}

/// the definition, a global
fn global(def: &tir::ExprDef) -> lir::Global {
    lir::Global {
        id: def.id(),
        symbol: def.name().to_string(),
        init: expression(def.body()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ir::kir::{self, ExprStore as _};
    use ir::location::{SourceId, Span};
    use ir::tir::ty::BuiltinType;

    fn node<T>(value: T) -> kir::Node<T> {
        kir::Node {
            value,
            span: Span::default(),
        }
    }

    fn one() -> tir::Expression {
        tir::Expression::Constant(tir::Constant::Number(node(1u8.into())))
    }

    #[test]
    fn globals_in_the_order_of_the_ids_then_main() {
        // `b := 1`, `a := b`, `Eval a`, `TypeOf b`
        let mut ids = kir::Module::new(kir::ModuleId(0), SourceId::File("m".into()));
        let mut declare = |name: &str| ids.declare_expr(node(name.to_string()), Span::default());
        let [b, a, eval, type_of] = ["b", "a", "_", "_"].map(&mut declare);
        let use_of = |id| tir::Expression::Variable(node(id), tir::Type::Builtin(BuiltinType::Nat));
        let named = |id, name: &str, body| {
            tir::ExprDef::new(id, body).with_name(tir::Name::Source(node(name.to_string())))
        };
        let mut tir = tir::Module::new(kir::ModuleId(0));
        tir.expr(named(b, "b", one()));
        tir.expr(named(a, "a", use_of(b)));
        tir.expr(tir::ExprDef::new(eval, use_of(a)));
        tir.expr(tir::ExprDef::new(type_of, use_of(b)));
        for cmd in [
            tir::Command::DefineExpr(b),
            tir::Command::DefineExpr(a),
            tir::Command::Eval(eval),
            tir::Command::TypeOf(type_of),
        ] {
            tir.command(cmd);
        }
        let lir = tir.generate();
        assert_eq!(
            lir,
            lir::Module {
                globals: vec![
                    lir::Global {
                        id: b,
                        symbol: "b".to_string(),
                        init: lir::Expression::Constant(lir::Constant::Nat(1u8.into())),
                    },
                    lir::Global {
                        id: a,
                        symbol: "a".to_string(),
                        init: lir::Expression::Global(b),
                    },
                ],
                // the `TypeOf` is not evaluated
                main: vec![lir::Output {
                    id: eval,
                    expr: lir::Expression::Global(a),
                }],
            }
        );
    }
}
