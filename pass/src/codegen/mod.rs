//! `tir` → `lir`: every definition becomes a global with a dense
//! `GlobalId`, type aliases are resolved and spans are dropped.
//!
//! The state is kept between calls, so the REPL can generate one command at a
//! time.

use errors::all;
use errors::{Errors, Message};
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
            .commands
            .iter()
            .filter_map(|cmd| match &cmd.kind {
                tir::CommandKind::ExpressionDefinition(def) => Some(codegen.definition(def)),
                tir::CommandKind::Eval(_)
                | tir::CommandKind::TypeOf(_)
                | tir::CommandKind::Help(_) => None,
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
            tir::Constant::Nat(n) => lir::Constant::Nat(n.clone()),
            tir::Constant::Bool(b) => lir::Constant::Bool(*b),
            tir::Constant::Char(c) => lir::Constant::Char(*c),
        }
    }

    /// expression
    pub fn expression(&self, expr: &tir::Expression) -> Result<lir::Expression, Errors> {
        match &expr.kind {
            tir::ExpressionKind::Constant(c) => Ok(lir::Expression::Constant(Self::constant(c))),
            tir::ExpressionKind::Variable(var) => self
                .globals
                .get(&var.value.id)
                .map(|id| lir::Expression::Global(*id))
                .ok_or_else(|| error::unknown_identifier(var).into()),
        }
    }

    /// definition: a new global
    pub fn definition(&mut self, def: &tir::ExpressionDefinition) -> Result<lir::Global, Errors> {
        let init = self.expression(&def.body)?;
        let tir::Pattern::Variable(var) = &def.pattern;
        let id = lir::GlobalId(self.globals.len());
        self.globals.insert(var.value.id, id);
        Ok(lir::Global {
            id,
            symbol: var.value.to_string(),
            ty: def.body.ty.builtin(),
            init,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ir::kir;
    use ir::kir::{ExprStore as _, ModuleStore as _, TypeStore as _};
    use ir::location::SourceId;
    use ir::location::Span;
    use ir::tir::ty::BuiltinType;

    /// a module of definitions `x`, the ids being made by `kir` only
    fn module() -> kir::Module {
        let mut program = kir::Program::default();
        let m = program.declare_module(SourceId::File("m".into()));
        program.building(m).clone()
    }

    fn name() -> kir::Node<String> {
        kir::Node {
            value: "x".to_string(),
            span: Span::default(),
        }
    }

    /// the expression definition `item` of a module
    fn expr_id(item: usize) -> tir::ExprId {
        let mut module = module();
        (0..=item)
            .map(|_| module.declare_expr(name(), Span::default()))
            .last()
            .expect("at least one")
    }

    fn var(name: &str, id: usize) -> tir::Node<tir::Identifier<tir::ExprId>> {
        tir::Node {
            value: tir::Identifier {
                name: name.to_string(),
                id: expr_id(id),
            },
            span: Span::default(),
        }
    }

    fn expr(kind: tir::ExpressionKind) -> tir::Expression {
        tir::Expression {
            kind,
            ty: tir::Type::Builtin(BuiltinType::Nat),
            span: Span::default(),
        }
    }

    /// `a := 3` then `b := a`
    #[test]
    fn definitions_become_dense_globals() {
        let mut codegen = Codegen::default();
        let def_a = tir::ExpressionDefinition {
            pattern: tir::Pattern::Variable(var("a", 0)),
            body: expr(tir::ExpressionKind::Constant(tir::Constant::Nat(
                3u8.into(),
            ))),
        };
        let global_a = codegen.definition(&def_a).unwrap();
        let def_b = tir::ExpressionDefinition {
            pattern: tir::Pattern::Variable(var("b", 1)),
            body: expr(tir::ExpressionKind::Variable(var("a", 0))),
        };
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
        let def = |name: &str, id: usize| tir::Command {
            kind: tir::CommandKind::ExpressionDefinition(Box::new(tir::ExpressionDefinition {
                pattern: tir::Pattern::Variable(var(name, id)),
                body: expr(tir::ExpressionKind::Constant(tir::Constant::Nat(
                    1u8.into(),
                ))),
            })),
        };
        let eval = tir::Command {
            kind: tir::CommandKind::Eval(expr(tir::ExpressionKind::Variable(var("a", 0)))),
        };
        let tir = tir::Module {
            id: module().id(),
            commands: vec![def("a", 0), eval, def("b", 1)],
        };
        let lir = tir.generate(&mut Codegen::default()).expect("no error");
        let ids: Vec<_> = lir.globals.iter().map(|global| global.id).collect();
        assert_eq!(ids, [lir::GlobalId(0), lir::GlobalId(1)]);
    }

    #[test]
    fn unknown_identifier_is_an_error() {
        let use_a = expr(tir::ExpressionKind::Variable(var("a", 0)));
        assert_eq!(
            Codegen::default()
                .expression(&use_a)
                .map_err(|err| err.code()),
            Err(901)
        );
    }

    #[test]
    fn alias_is_resolved() {
        let mut codegen = Codegen::default();
        let def = tir::ExpressionDefinition {
            pattern: tir::Pattern::Variable(var("c", 1)),
            body: tir::Expression {
                kind: tir::ExpressionKind::Constant(tir::Constant::Char('x')),
                ty: tir::Type::Alias {
                    name: tir::Identifier {
                        name: "T".to_string(),
                        id: module().declare_type(name(), Span::default()),
                    },
                    ty: Box::new(tir::Type::Builtin(BuiltinType::Char)),
                },
                span: Span::default(),
            },
        };
        assert_eq!(codegen.definition(&def).unwrap().ty, lir::Type::Char);
    }
}
