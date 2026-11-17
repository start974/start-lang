//! `kir` → `tir`: the types of `kir` (written or inferred) checked, every
//! expression gets its type; the module keeps the layout of `kir` (its
//! definitions by id, its commands). Each node checks its content in an
//! `Env` it leaves unchanged: a module declares its definitions in a sub
//! env; the caller keeps the module for the next ones (`Env::keep`).

use diagnostic::Errors;

mod checking;
mod env;
mod error;
pub use env::Env;

type Result<T, E = Errors> = std::result::Result<T, E>;

/// `kir` → `tir`, on each node: `kir.type_check(&env)`; `env` is unchanged,
/// keeping the module for the next ones is up to the caller (`Env::keep`)
pub trait TypeChecking {
    /// what the node gives: the module checked, a definition, an
    /// expression, a type as given
    type Output;

    /// check `self` in `env`
    fn type_check(self, env: &Env) -> Self::Output;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inference::{self, Inferring as _};
    use crate::lexing::Lexing as _;
    use crate::lowering::Lowering as _;
    use crate::parsing::Parsing as _;
    use crate::resolution::{self, Resolving as _};
    use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
    use ir::kir::{Documented as _, Named as _};
    use ir::location::FileKind;
    use ir::location::{SourceId, Spanned as _};
    use ir::tir;
    use ir::tir::Typed as _;
    use ir::tir::ty::BuiltinType;

    /// the passes up to the type checking, on the inputs of one project; an
    /// input with errors is forgotten, as `compile` does
    #[derive(Default, Clone)]
    struct Session {
        resolver: resolution::Env,
        inference: inference::Env<'static>,
        env: Env<'static>,
        /// inputs typed so far, with errors or not
        inputs: usize,
    }

    impl Session {
        /// type `src`: the type of each command, or the error codes
        fn run(&mut self, src: &str) -> std::result::Result<Vec<String>, Vec<i32>> {
            let before = self.clone();
            let typed = self.typed(src);
            if typed.is_err() {
                *self = Session {
                    inputs: self.inputs,
                    ..before
                };
            }
            typed
                .map(|module| {
                    let types = module.commands().iter().map(|cmd| match cmd {
                        tir::Command::DefineExpr(id)
                        | tir::Command::Eval(id)
                        | tir::Command::TypeOf(id) => format!("{:?}", module[*id].ty()),
                        tir::Command::DefineType(id) => {
                            format!("{:?}", self.env.ty(*id).expect("kept"))
                        }
                        tir::Command::HelpExpr(_) | tir::Command::HelpType(_) => "help".to_string(),
                    });
                    types.collect()
                })
                .map_err(|errs| errs.into_iter().map(|err| err.code()).collect())
        }

        fn typed(&mut self, src: &str) -> Result<tir::Module> {
            // a module per input, named as in the TUI
            self.inputs += 1;
            src.lex(SourceId::Tui(self.inputs), FileKind::Sandbox)
                .map_errors(|err| diagnostic::Error::of(&err))
                .and_then(|tokens| tokens.parse().map_errors(|err| diagnostic::Error::of(&err)))
                .and_then(|pir| pir.lower().map_errors(|err| diagnostic::Error::of(&err)))
                .into_result()
                .and_then(|sir| sir.resolve(&self.resolver).into_result())
                .map(|kir| kir.infer(&self.inference))
                .inspect(|kir| self.inference.keep(kir))
                .inspect(|kir| self.resolver.keep(kir.clone()))
                .and_then(|kir| kir.type_check(&self.env))
                .inspect(|tir| self.env.keep(tir))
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
            type_source("def a := 3.\n#eval a.\n#eval 'c'.\n#eval true."),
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
            type_source("type T := char.\ndef c : T := 'x'.\n#eval (c : T)."),
            Ok(vec![char.clone(), char.clone(), char])
        );
    }

    #[test]
    fn restriction_unfolds_the_type_and_leaves_the_expression() {
        let mut session = Session::default();
        let module = session
            .typed("type T := char.\n#eval ('x' : T).")
            .ok()
            .unwrap();
        let tir::Command::Eval(id) = &module.commands()[1] else {
            panic!("an #eval");
        };
        let expr = module[*id].body();
        assert_eq!(expr.ty(), &tir::Type::Builtin(BuiltinType::Char));
        // `e : ty` leaves `e`: the span of `'x'`
        assert_eq!((expr.span().start(), expr.span().end()), (23, 26));
    }

    #[test]
    fn every_type_error() {
        assert_eq!(
            type_source("#eval 3 : char.\ndef c : bool := 'x'."),
            Err(vec![701, 701])
        );
    }

    #[test]
    fn no_cascade_from_a_broken_definition() {
        // only the original errors: the uses of `a` and `b` fail silently
        assert_eq!(
            type_source("def a : char := 1.\n#eval a.\ndef b := a.\n#check b.\n#eval 2 : bool."),
            Err(vec![701, 701])
        );
    }

    #[test]
    fn input_forgotten_after_an_error() {
        let mut session = Session::default();
        assert!(session.run("def a := 1.\n#eval 1 : char.").is_err());
        // `a` was not kept: the input had an error
        assert_eq!(session.run("#eval a."), Err(vec![501]));
        assert!(session.run("def a := 1.").is_ok());
        assert_eq!(session.run("#eval a."), Ok(vec![builtin(BuiltinType::Nat)]));
    }

    #[test]
    fn documentation_of_the_definitions() {
        let module = Session::default()
            .typed("(** the answer *) def a := 42.\n#help a.")
            .ok()
            .unwrap();
        let a = &module.exprs()[0];
        assert_eq!(a.name(), "a");
        assert_eq!(a.doc().lines(), ["the answer".to_string()]);
        let tir::Command::HelpExpr(var) = &module.commands()[1] else {
            panic!("a #help");
        };
        assert_eq!(&module[var.value], a);
    }

    #[test]
    fn definition_as_in_the_kir() {
        let mut session = Session::default();
        let module = session
            .typed("type T := nat.\n(** the answer *) def a : T := 42.")
            .ok()
            .unwrap();
        let tir::Command::DefineExpr(id) = &module.commands()[1] else {
            panic!("a definition");
        };
        let def = &module[*id];
        assert_eq!(def.name(), "a");
        assert_eq!(def.doc().lines(), ["the answer".to_string()]);
        assert_eq!((def.span().start(), def.span().end()), (37, 38));
        assert_eq!(def.ty(), &tir::Type::Builtin(BuiltinType::Nat));
        assert_eq!(def.id().to_string(), "0.0");
        let t = &module.types()[0];
        assert_eq!(
            (t.name(), session.env.ty(t.id())),
            ("T", Some(&tir::Type::Builtin(BuiltinType::Nat)))
        );
    }

    #[test]
    fn typed_commands_kept_with_errors() {
        let errors = Session::default()
            .typed("#eval 1.\n#eval 1 : char.\n#check 'c'.")
            .err()
            .unwrap_or_default();
        assert_eq!(errors.len(), 1);
        let recovery = (&errors).into_iter().next().and_then(|err| err.recovery());
        assert_eq!(
            recovery.map(|msg| Plain.message(msg, Part::Text)),
            Some("the command is left out".to_string())
        );
    }

    /// `src`, a `.scod` file, resolved, inferred and checked: the type of
    /// each expression definition, or the error codes
    fn forward(src: &str) -> std::result::Result<Vec<tir::Type>, Vec<i32>> {
        src.lex(SourceId::File("m.scod".into()), FileKind::Code)
            .map_errors(|err| diagnostic::Error::of(&err))
            .and_then(|tokens| tokens.parse().map_errors(|err| diagnostic::Error::of(&err)))
            .and_then(|pir| pir.lower().map_errors(|err| diagnostic::Error::of(&err)))
            .into_result()
            .and_then(|sir| sir.resolve(&resolution::Env::default()).into_result())
            .map(|kir| kir.infer(&inference::Env::default()))
            .and_then(|kir| kir.type_check(&Env::default()))
            .map(|tir| tir.exprs().iter().map(|def| def.ty().clone()).collect())
            .map_err(|errs| errs.into_iter().map(|err| err.code()).collect())
    }

    #[test]
    fn a_forward_use_checked() {
        let nat = tir::Type::Builtin(BuiltinType::Nat);
        assert_eq!(
            forward("def a := b.\ndef b := 1."),
            Ok(vec![nat.clone(), nat])
        );
        let char_ = tir::Type::Builtin(BuiltinType::Char);
        assert_eq!(
            forward("type A := B.\ntype B := char.\ndef c : A := 'x'."),
            Ok(vec![char_])
        );
    }

    #[test]
    fn a_cycle_stops_before_the_type_checking() {
        // an error of the resolution: the type checking never sees it
        assert_eq!(forward("def a := b.\ndef b := a."), Err(vec![505]));
    }

    #[test]
    fn a_forward_type_kept() {
        let tir = "type A := B.\ntype B := char."
            .lex(SourceId::File("m.scod".into()), FileKind::Code)
            .map_errors(|err| diagnostic::Error::of(&err))
            .and_then(|tokens| tokens.parse().map_errors(|err| diagnostic::Error::of(&err)))
            .and_then(|pir| pir.lower().map_errors(|err| diagnostic::Error::of(&err)))
            .into_result()
            .and_then(|sir| sir.resolve(&resolution::Env::default()).into_result())
            .map(|kir| kir.infer(&inference::Env::default()))
            .and_then(|kir| kir.type_check(&Env::default()))
            .ok()
            .unwrap();
        let mut env = Env::default();
        env.keep(&tir);
        let a = tir.types()[0].id();
        assert_eq!(env.ty(a), Some(&tir::Type::Builtin(BuiltinType::Char)));
    }

    #[test]
    fn a_type_kept_as_given() {
        let module = Session::default()
            .typed("type T := nat.\ndef a : T := 1.\ndef b := 2.")
            .ok()
            .unwrap();
        let t = module.types()[0].id();
        let [a, b] = [&module.exprs()[0], &module.exprs()[1]];
        assert!(matches!(a.annotation(), tir::TypeAnnotation::Variable(var) if var.value == t));
        assert!(matches!(b.annotation(), tir::TypeAnnotation::Builtin(_)));
        assert_eq!(a.ty(), &tir::Type::Builtin(BuiltinType::Nat));
    }

    #[test]
    fn an_inferred_type_checked() {
        // `a : nat`, inferred, used where a `char` is written
        assert_eq!(
            type_source("def a := 1.\ndef b : char := a."),
            Err(vec![701])
        );
    }

    #[test]
    fn the_env_unchanged_by_a_module() {
        let kir = "type T := bool.\ndef a : T := true."
            .lex(SourceId::Tui(1), FileKind::Sandbox)
            .map_errors(|err| diagnostic::Error::of(&err))
            .and_then(|tokens| tokens.parse().map_errors(|err| diagnostic::Error::of(&err)))
            .and_then(|pir| pir.lower().map_errors(|err| diagnostic::Error::of(&err)))
            .into_result()
            .and_then(|sir| sir.resolve(&resolution::Env::default()).into_result())
            .map(|kir| kir.infer(&inference::Env::default()))
            .ok()
            .unwrap();
        let env = Env::default();
        let module = kir.type_check(&env).ok().unwrap();
        // its definitions declared in a sub env only
        assert_eq!(env.expr(module.exprs()[0].id()), None);
        assert_eq!(env.ty(module.types()[0].id()), None);
    }
}
