//! `kir` → `tir`: every expression gets its type; the module keeps the
//! layout of `kir` (its definitions by id, its commands).

use errors::all;
use errors::{Errors, Message, ResultErrors as _};

mod error;

use ir::kir::{Documented as _, Named as _};
use ir::location::Spanned as _;
use ir::tir::Typed as _;
use ir::{kir, tir};
use std::collections::HashMap;

/// the modules typed so far (the previous inputs of the TUI), kept by the
/// caller (`keep`): the next modules use their definitions, by id
#[derive(Debug, Default, Clone)]
pub struct TypeChecker {
    /// each one at the index of its id
    modules: Vec<tir::Module>,
}

type Result<T, E = Errors> = std::result::Result<T, E>;

impl TypeChecker {
    /// `module`, typed, kept: the next modules use its definitions
    pub fn keep(&mut self, module: tir::Module) {
        self.modules.push(module);
    }

    /// the module `id`, if kept
    fn module(&self, id: tir::ModuleId) -> Option<&tir::Module> {
        self.modules.get(id.0).filter(|module| module.id() == id)
    }

    /// the expression definition `id`, of a kept module
    pub fn expr(&self, id: tir::ExprId) -> Option<&tir::ExprDef> {
        self.module(id.parent()).map(|module| &module[id])
    }

    /// the type definition `id`, of a kept module, as written
    pub fn type_def(&self, id: tir::TypeId) -> Option<&tir::TypeDef> {
        self.module(id.parent()).map(|module| &module[id])
    }

    /// `ty`, a type of a kept module, unfolded: its uses of type definitions
    /// replaced by the type they stand for
    pub fn unfold(&self, ty: &kir::Type) -> Option<tir::Type> {
        match ty.kind() {
            kir::TypeKind::Builtin(builtin) => Some(tir::Type::Builtin(builtin.value)),
            kir::TypeKind::Variable(var) => self.unfold(self.type_def(var.value)?.ty()?),
            kir::TypeKind::Error(_) => None,
        }
    }
}

/// the names of the definitions of the kept modules, for a `Help` on one
impl tir::NamedStore<tir::ExprId> for TypeChecker {
    fn name_of(&self, id: tir::ExprId) -> &str {
        self.expr(id).expect("a definition of a kept module").name()
    }
}

impl tir::NamedStore<tir::TypeId> for TypeChecker {
    fn name_of(&self, id: tir::TypeId) -> &str {
        self.type_def(id)
            .expect("a definition of a kept module")
            .name()
    }
}

/// `kir` → `tir`: `kir.type_check(&type_checker)`
pub trait TypeChecking {
    /// type every command of the module, after the modules `type_checker` keeps:
    /// the module typed, or every error; keeping it is up to the caller
    /// (`TypeChecker::keep`)
    fn type_check(&self, type_checker: &TypeChecker) -> Result<tir::Module>;
}

/// a module to type: its definitions in the order of its commands, then
/// put in the order of their ids
impl TypeChecking for kir::Module {
    fn type_check(&self, type_checker: &TypeChecker) -> Result<tir::Module> {
        let mut checker = Checker {
            type_checker,
            module: self.id(),
            exprs: HashMap::new(),
            types: HashMap::new(),
        };
        let typed = self.commands().iter().map(|cmd| {
            checker.command(cmd, self).map_err(|errs| {
                errs.into_iter()
                    .map(|err| err.with_recovery(Message::text("the command is left out")))
                    .collect()
            })
        });
        all::<_, Vec<_>>(typed)?;
        let mut module =
            tir::Module::new(self.id(), self.source().clone()).with_doc(self.doc().clone());
        for def in self.exprs() {
            let def = checker.exprs.remove(&def.id());
            module.expr(def.expect("every definition typed by its command"));
        }
        for def in self.types() {
            module.ty(def.clone());
        }
        for cmd in self.commands() {
            module.command(cmd.clone());
        }
        Ok(module)
    }
}

/// the typing of one module: its definitions typed so far
struct Checker<'a> {
    /// the previous modules
    type_checker: &'a TypeChecker,
    /// the module being typed
    module: tir::ModuleId,
    exprs: HashMap<tir::ExprId, tir::ExprDef>,
    /// the type each type definition stands for, unfolded
    types: HashMap<tir::TypeId, tir::Type>,
}

impl Checker<'_> {
    /// type one command of `module`: the definition it places, or check the
    /// one it asks for
    fn command(&mut self, cmd: &kir::Command, module: &kir::Module) -> Result<()> {
        match cmd.kind() {
            kir::CommandKind::DefineExpr(id)
            | kir::CommandKind::Eval(id)
            | kir::CommandKind::TypeOf(id) => self.definition(&module[*id]),
            kir::CommandKind::DefineType(id) => self.type_definition(&module[*id]),
            kir::CommandKind::HelpExpr(var) => self.expr_ty(var.value).map(|_| ()),
            kir::CommandKind::HelpType(var) => self.type_of(var.value).map(|_| ()),
            // already reported by the resolution
            kir::CommandKind::LeftOut(_) => Ok(()),
        }
    }

    /// the type of the expression definition `id`; none, silently, for a
    /// definition whose typing failed (already reported): the resolution
    /// resolved every name
    fn expr_ty(&self, id: tir::ExprId) -> Result<&tir::Type> {
        let def = if id.parent() == self.module {
            self.exprs.get(&id)
        } else {
            self.type_checker.expr(id)
        };
        def.map(|def| def.ty())
            .ok_or_else(|| std::iter::empty().collect())
    }

    /// the type the type definition `id` stands for, unfolded, as `expr_ty`
    fn type_of(&self, id: tir::TypeId) -> Result<tir::Type> {
        let ty = if id.parent() == self.module {
            self.types.get(&id).cloned()
        } else {
            (self.type_checker.type_def(id))
                .and_then(|def| def.ty())
                .and_then(|ty| self.type_checker.unfold(ty))
        };
        ty.ok_or_else(|| std::iter::empty().collect())
    }

    /// `expr` restricted to `ty`; a mismatch is reported on `expr`, the thing
    /// to change
    fn restrict(expr: tir::Expression, ty: tir::Type) -> Result<tir::Expression> {
        if expr.ty == ty {
            Ok(expr)
        } else {
            Err(error::unexpected_type(&ty, &expr.ty, expr.span).into())
        }
    }

    /// convert expression
    fn expression(&self, expression: &kir::Expression) -> Result<tir::Expression> {
        let (kind, ty) = match expression.kind() {
            kir::ExpressionKind::Constant(c) => {
                let ty = tir::Type::Builtin(c.ty());
                (tir::ExpressionKind::Constant(c.clone()), ty)
            }
            kir::ExpressionKind::Variable(var) => {
                let ty = self.expr_ty(var.value)?.clone();
                (tir::ExpressionKind::Variable(var.clone()), ty)
            }
            kir::ExpressionKind::Typed { expr, ty: sir_ty } => {
                let (expr, ty) = self.expression(expr).combine(self.ty(sir_ty))?;
                let expr = Self::restrict(expr, ty)?;
                (expr.kind, expr.ty)
            }
            // already reported by the resolution
            kir::ExpressionKind::Error(_) => return Err(std::iter::empty().collect()),
        };
        Ok(tir::Expression {
            kind,
            ty,
            span: expression.span(),
        })
    }

    /// convert type, unfolded: a use of a type definition is the type it
    /// stands for
    fn ty(&self, ty: &kir::Type) -> Result<tir::Type> {
        match ty.kind() {
            kir::TypeKind::Builtin(builtin) => Ok(tir::Type::Builtin(builtin.value)),
            kir::TypeKind::Variable(var) => self.type_of(var.value),
            // already reported by the resolution
            kir::TypeKind::Error(_) => Err(std::iter::empty().collect()),
        }
    }

    /// type the expression definition `def` and add it; a definition that
    /// fails is not added
    fn definition(&mut self, def: &kir::ExprDef) -> Result<()> {
        let body = def.body().expect("a placed definition is resolved");
        let (body, ty) = self
            .expression(body)
            .combine(def.ty().map(|ty| self.ty(ty)).transpose())?;
        let body = match ty {
            Some(ty) => Self::restrict(body, ty)?,
            None => body,
        };
        let typed = tir::ExprDef::new(
            def.id(),
            def.name_node().clone(),
            def.span(),
            def.doc().clone(),
            body,
        );
        self.exprs.insert(def.id(), typed);
        Ok(())
    }

    /// the type the type definition `def` stands for, unfolded and kept; a
    /// definition that fails is not kept (the module keeps the one of `kir`)
    fn type_definition(&mut self, def: &kir::TypeDef) -> Result<()> {
        let ty = self.ty(def.ty().expect("a `DefineType` is resolved"))?;
        self.types.insert(def.id(), ty);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Lexing as _;
    use crate::lowering::Lowering as _;
    use crate::parsing::Parsing as _;
    use crate::resolution::{self, ResolveShadowed as _};
    use ir::location::SourceId;
    use ir::tir::ty::BuiltinType;

    /// the passes up to typing, on the inputs of one project; an input with
    /// errors is forgotten, as `compile` does
    #[derive(Default)]
    struct Session {
        resolver: resolution::Env<'static>,
        type_checker: TypeChecker,
        /// inputs typed so far, with errors or not
        inputs: usize,
    }

    impl Session {
        /// type `src`: the type of each command, or the error codes
        fn run(&mut self, src: &str) -> std::result::Result<Vec<String>, Vec<i32>> {
            let (resolver, type_checker) = (self.resolver.clone(), self.type_checker.clone());
            let typed = self.typed(src);
            if typed.is_err() {
                (self.resolver, self.type_checker) = (resolver, type_checker);
            }
            typed
                .map(|module| {
                    let types = module.commands().iter().map(|cmd| match cmd.kind() {
                        tir::CommandKind::DefineExpr(id)
                        | tir::CommandKind::Eval(id)
                        | tir::CommandKind::TypeOf(id) => format!("{:?}", module[*id].ty()),
                        tir::CommandKind::DefineType(id) => {
                            let ty = module[*id].ty().expect("defined");
                            format!("{:?}", self.type_checker.unfold(ty).expect("kept"))
                        }
                        tir::CommandKind::HelpExpr(_) | tir::CommandKind::HelpType(_) => {
                            "help".to_string()
                        }
                        tir::CommandKind::LeftOut(_) => "left out".to_string(),
                    });
                    types.collect()
                })
                .map_err(|errs| errs.into_iter().map(|err| err.code()).collect())
        }

        fn typed(&mut self, src: &str) -> Result<tir::Module> {
            // a module per input, named as in the TUI
            self.inputs += 1;
            src.lex(SourceId::Tui(self.inputs))
                .and_then(|tokens| tokens.parse())
                .into_result()
                .map(|pir| pir.lower())
                .and_then(|sir| sir.resolve_shadowed(&self.resolver).into_result())
                .inspect(|kir| self.resolver.keep(kir.clone()))
                .and_then(|kir| kir.type_check(&self.type_checker))
                .inspect(|tir| self.type_checker.keep(tir.clone()))
        }
    }

    fn type_source(src: &str) -> std::result::Result<Vec<String>, Vec<i32>> {
        Session::default().run(src)
    }

    fn builtin(kind: BuiltinType) -> String {
        format!("{:?}", tir::Type::Builtin(kind))
    }

    #[test]
    fn constants_and_variables() {
        assert_eq!(
            type_source("Def a := 3.\nEval a.\nEval 'c'.\nEval true."),
            Ok(vec![
                builtin(BuiltinType::Nat),
                builtin(BuiltinType::Nat),
                builtin(BuiltinType::Char),
                builtin(BuiltinType::Bool)
            ])
        );
    }

    #[test]
    fn a_use_of_a_type_definition_is_its_type() {
        let char = builtin(BuiltinType::Char);
        assert_eq!(
            type_source("Type T := char.\nDef c : T := 'x'.\nEval (c : T)."),
            Ok(vec![char.clone(), char.clone(), char])
        );
    }

    #[test]
    fn restriction_unfolds_the_type_and_keeps_the_span() {
        let mut session = Session::default();
        let module = session
            .typed("Type T := char.\nEval ('x' : T).")
            .ok()
            .unwrap();
        let tir::CommandKind::Eval(id) = module.commands()[1].kind() else {
            panic!("an Eval");
        };
        let expr = module[*id].body();
        assert_eq!(expr.ty, tir::Type::Builtin(BuiltinType::Char));
        // the parentheses are not in it
        assert_eq!((expr.span.start(), expr.span.end()), (22, 29));
    }

    #[test]
    fn every_type_error() {
        assert_eq!(
            type_source("Eval 3 : char.\nDef c : bool := 'x'."),
            Err(vec![302, 302])
        );
    }

    #[test]
    fn no_cascade_from_a_broken_definition() {
        // only the original errors: the uses of `a` and `b` fail silently
        assert_eq!(
            type_source("Def a : char := 1.\nEval a.\nDef b := a.\nTypeOf b.\nEval 2 : bool."),
            Err(vec![302, 302])
        );
    }

    #[test]
    fn input_forgotten_after_an_error() {
        let mut session = Session::default();
        assert!(session.run("Def a := 1.\nEval 1 : char.").is_err());
        // `a` was not kept: the input had an error
        assert_eq!(session.run("Eval a."), Err(vec![301]));
        assert!(session.run("Def a := 1.").is_ok());
        assert_eq!(session.run("Eval a."), Ok(vec![builtin(BuiltinType::Nat)]));
    }

    #[test]
    fn documentation_of_the_definitions() {
        let mut session = Session::default();
        assert!(
            session
                .run("(** the answer *) Def a := 42.\nHelp a.")
                .is_ok()
        );
        let module = &session.type_checker.modules[0];
        let a = &module.exprs()[0];
        assert_eq!(a.name(), "a");
        assert_eq!(a.doc().lines(), ["the answer".to_string()]);
        let tir::CommandKind::HelpExpr(var) = module.commands()[1].kind() else {
            panic!("a Help");
        };
        assert_eq!(session.type_checker.expr(var.value), Some(a));
    }

    #[test]
    fn definition_as_in_the_kir() {
        let mut session = Session::default();
        let module = session
            .typed("Type T := nat.\n(** the answer *) Def a : T := 42.")
            .ok()
            .unwrap();
        let tir::CommandKind::DefineExpr(id) = module.commands()[1].kind() else {
            panic!("a definition");
        };
        let def = &module[*id];
        assert_eq!(def.name(), "a");
        assert_eq!(def.doc().lines(), ["the answer".to_string()]);
        assert_eq!((def.span().start(), def.span().end()), (37, 48));
        assert_eq!(def.ty(), &tir::Type::Builtin(BuiltinType::Nat));
        assert_eq!(def.id().to_string(), "0.0");
        let t = &module.types()[0];
        let unfolded = session.type_checker.unfold(t.ty().expect("defined"));
        assert_eq!(
            (t.name(), unfolded),
            ("T", Some(tir::Type::Builtin(BuiltinType::Nat)))
        );
    }

    #[test]
    fn typed_commands_kept_with_errors() {
        let mut session = Session::default();
        let errors = "Eval 1.\nEval 1 : char.\nTypeOf 'c'."
            .lex(SourceId::File("test.snbx".into()))
            .and_then(|tokens| tokens.parse())
            .into_result()
            .map(|pir| pir.lower())
            .and_then(|sir| sir.resolve_shadowed(&session.resolver).into_result())
            .inspect(|kir| session.resolver.keep(kir.clone()))
            .and_then(|kir| kir.type_check(&session.type_checker))
            .err()
            .unwrap_or_default();
        assert_eq!(errors.len(), 1);
        let recovery = (&errors).into_iter().next().and_then(|err| err.recovery());
        assert_eq!(
            recovery.map(|msg| msg.make_string(&pp::MessageTheme::default())),
            Some("the command is left out".to_string())
        );
    }
}
