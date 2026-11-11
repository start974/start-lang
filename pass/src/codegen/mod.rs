//! `tir` → `lir`: every definition becomes a global with a dense
//! `GlobalId`, type aliases are resolved and spans are dropped.
//!
//! The state is kept between calls, so the REPL can generate one command at a
//! time.

use errors::all;
use errors::{Errors, Message};
use ir::tir::{Named as _, Typed as _};
use ir::{lir, tir};
use std::collections::HashMap;

mod error;

// ============================================================================
// Codegen
// ============================================================================

/// generates the modules one after the other: the globals of the previous
/// modules (the previous inputs of the TUI) are kept
#[derive(Debug, Default, Clone)]
pub struct Codegen {
    /// global of every generated definition
    globals: HashMap<tir::ExprId, lir::GlobalId>,
}

/// `tir` → `lir`: `tir.generate(&mut codegen)`
pub trait Generating {
    /// code of the typed module: a global per definition, in order, after
    /// the globals `codegen` keeps of the previous modules; or every
    /// (internal) error; the commands are generated apart
    /// (`Codegen::expression`)
    fn generate(&self, codegen: &mut Codegen) -> Result<lir::Module, Errors>;
}

impl Generating for tir::Module {
    fn generate(&self, codegen: &mut Codegen) -> Result<lir::Module, Errors> {
        let globals = self
            .commands()
            .iter()
            .filter_map(|cmd| match cmd.kind() {
                tir::CommandKind::DefineExpr(id) => Some(codegen.definition(&self[*id])),
                _ => None,
            })
            .map(|global| {
                global.map_err(|errs| {
                    errs.into_iter()
                        .map(|err| err.with_recovery(Message::text("the command is left out")))
                        .collect()
                })
            });
        all(globals).map(|globals| lir::Module { globals })
    }
}

impl Codegen {
    /// constant
    pub fn constant(constant: &tir::Constant) -> lir::Constant {
        match constant {
            tir::Constant::Number(n) => lir::Constant::Nat(n.value.clone()),
            tir::Constant::Bool(b) => lir::Constant::Bool(b.value),
            tir::Constant::Character(c) => lir::Constant::Char(c.value),
        }
    }

    /// expression
    pub fn expression(&self, expr: &tir::Expression) -> Result<lir::Expression, Errors> {
        match &expr.kind {
            tir::ExpressionKind::Constant(c) => Ok(lir::Expression::Constant(Self::constant(c))),
            tir::ExpressionKind::Variable(var) => self
                .globals
                .get(&var.value)
                .map(|id| lir::Expression::Global(*id))
                .ok_or_else(|| error::unknown_identifier(var).into()),
        }
    }

    /// definition: a new global
    pub fn definition(&mut self, def: &tir::ExprDef) -> Result<lir::Global, Errors> {
        let init = self.expression(def.body())?;
        let id = lir::GlobalId(self.globals.len());
        self.globals.insert(def.id(), id);
        Ok(lir::Global {
            id,
            symbol: format!("{}@{}", def.name(), def.id()),
            ty: def.ty().builtin(),
            init,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ir::kir;
    use ir::kir::ExprStore as _;
    use ir::location::SourceId;
    use ir::location::Span;
    use ir::tir::ty::BuiltinType;

    /// a module of definitions `x`, the ids being made by `kir` only
    fn module() -> kir::Module {
        kir::Module::new(kir::ModuleId(0), SourceId::File("m".into()))
    }

    fn node<T>(value: T) -> kir::Node<T> {
        kir::Node {
            value,
            span: Span::default(),
        }
    }

    fn name() -> kir::Node<String> {
        node("x".to_string())
    }

    /// the expression definition `item` of a module
    fn expr_id(item: usize) -> tir::ExprId {
        let mut module = module();
        (0..=item)
            .map(|_| module.declare_expr(name(), Span::default()))
            .last()
            .expect("at least one")
    }

    /// a use of the expression definition `item` of a module
    fn var(item: usize) -> tir::Node<tir::ExprId> {
        node(expr_id(item))
    }

    fn expr(kind: tir::ExpressionKind) -> tir::Expression {
        tir::Expression {
            kind,
            ty: tir::Type::Builtin(BuiltinType::Nat),
            span: Span::default(),
        }
    }

    /// the definition `name`, the expression `item` of a module, standing for
    /// `body`
    fn def(name: &str, item: usize, body: tir::Expression) -> tir::ExprDef {
        tir::ExprDef::new(
            expr_id(item),
            tir::Name::Source(node(name.to_string())),
            Span::default(),
            tir::Documentation::default(),
            body,
        )
    }

    fn one() -> tir::Expression {
        expr(tir::ExpressionKind::Constant(tir::Constant::Number(node(
            1u8.into(),
        ))))
    }

    /// `a := 3` then `b := a`
    #[test]
    fn definitions_become_dense_globals() {
        let mut codegen = Codegen::default();
        let def_a = def(
            "a",
            0,
            expr(tir::ExpressionKind::Constant(tir::Constant::Number(node(
                3u8.into(),
            )))),
        );
        let global_a = codegen.definition(&def_a).unwrap();
        let def_b = def("b", 1, expr(tir::ExpressionKind::Variable(var(0))));
        let global_b = codegen.definition(&def_b).unwrap();

        assert_eq!(global_a.id, lir::GlobalId(0));
        assert_eq!(global_a.symbol, "a@0.0");
        assert_eq!(global_a.ty, lir::Type::Nat);
        assert_eq!(
            global_a.init,
            lir::Expression::Constant(lir::Constant::Nat(3u8.into()))
        );
        assert_eq!(global_b.id, lir::GlobalId(1));
        assert_eq!(global_b.init, lir::Expression::Global(global_a.id));
    }

    #[test]
    fn a_global_per_definition_of_the_module() {
        // `a := 1`, `Eval a`, `b := 1`
        let mut tir = tir::Module::new(tir::ModuleId(0), SourceId::File("m".into()));
        tir.expr(def("a", 0, one()));
        let evaluated = tir::ExprDef::new(
            expr_id(1),
            tir::Name::Fresh,
            Span::default(),
            tir::Documentation::default(),
            expr(tir::ExpressionKind::Variable(var(0))),
        );
        tir.expr(evaluated);
        tir.expr(def("b", 2, one()));
        for cmd in [
            tir::Command::define_expr(&tir, expr_id(0)),
            tir::Command::eval(&tir, expr_id(1)),
            tir::Command::define_expr(&tir, expr_id(2)),
        ] {
            tir.command(cmd);
        }
        let lir = tir.generate(&mut Codegen::default()).expect("no error");
        let ids: Vec<_> = lir.globals.iter().map(|global| global.id).collect();
        assert_eq!(ids, [lir::GlobalId(0), lir::GlobalId(1)]);
    }

    #[test]
    fn unknown_identifier_is_an_error() {
        let use_a = expr(tir::ExpressionKind::Variable(var(0)));
        assert_eq!(
            Codegen::default()
                .expression(&use_a)
                .map_err(|err| err.code()),
            Err(901)
        );
    }

    #[test]
    fn type_of_the_global() {
        let mut codegen = Codegen::default();
        let def = def(
            "c",
            1,
            tir::Expression {
                kind: tir::ExpressionKind::Constant(tir::Constant::Character(node('x'))),
                ty: tir::Type::Builtin(BuiltinType::Char),
                span: Span::default(),
            },
        );
        assert_eq!(codegen.definition(&def).unwrap().ty, lir::Type::Char);
    }
}
