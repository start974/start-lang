//! `kir` → `kir`: every expression definition without a written type gets
//! the type of its body, in the order of the dependency graph (a definition
//! after the ones it uses); a type it cannot find (a body with an error)
//! stays empty, the type checking gives the error. Each node infers its content,
//! in an `Env` it leaves unchanged: a module declares its definitions in a
//! sub env; the caller keeps their types for the next modules (`Env::keep`).

mod env;
mod inferring;
pub use env::Env;

/// `kir` → `kir`, on each node: `kir.infer(&env)`; `env` is unchanged,
/// keeping the types of the module for the next ones is up to the caller
/// (`Env::keep`)
pub trait Inferring {
    /// what the node gives: the module typed, the type of a definition or of
    /// an expression
    type Output;

    /// infer `self` in `env`
    fn infer(self, env: &Env) -> Self::Output;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Lexing as _;
    use crate::lowering::Lowering as _;
    use crate::parsing::Parsing as _;
    use crate::resolution::{self, Resolving as _};
    use ir::kir;
    use ir::kir::printer::{In, Plain, Printer};
    use ir::location::FileKind;
    use ir::location::SourceId;

    /// `src`, a file of `source`, of `kind`, lexed, parsed and lowered
    fn lowered(source: SourceId, kind: FileKind, src: &str) -> ir::sir::File {
        src.lex(source, kind)
            .map_errors(|err| diagnostic::Error::of(&err))
            .and_then(|tokens| tokens.parse().map_errors(|err| diagnostic::Error::of(&err)))
            .and_then(|pir| pir.lower().map_errors(|err| diagnostic::Error::of(&err)))
            .into_result()
            .unwrap_or_else(|_| panic!("lexing or parsing error in {src}"))
    }

    /// `module` printed
    fn show(module: &kir::Module) -> String {
        let shown = In {
            value: module,
            names: module,
        };
        Plain.to_string(&shown)
    }

    /// `src`, the input `n`, resolved after `scope`, inferred in `env`, then
    /// kept in both
    fn inferred(scope: &mut resolution::Env, env: &mut Env, n: usize, src: &str) -> kir::Module {
        let module = lowered(SourceId::Tui(n), FileKind::Sandbox, src)
            .resolve(scope)
            .into_result()
            .expect("no resolution error")
            .infer(env);
        env.keep(&module);
        scope.keep(module.clone());
        module
    }

    /// `src` alone, inferred and printed
    fn infer(src: &str) -> String {
        show(&inferred(
            &mut resolution::Env::default(),
            &mut Env::default(),
            1,
            src,
        ))
    }

    /// `src`, a `.scod` file, resolved (with its errors), not inferred
    fn resolved(src: &str) -> kir::Module {
        lowered(SourceId::File("m.scod".into()), FileKind::Code, src)
            .resolve(&resolution::Env::default())
            .value
    }

    /// `src`, a `.scod` file, resolved (with its errors) and inferred
    fn forward(src: &str) -> kir::Module {
        resolved(src).infer(&Env::default())
    }

    /// `ty`, a type of `module`, printed
    fn shown(module: &kir::Module, ty: &kir::Type) -> String {
        let shown = In {
            value: ty,
            names: module,
        };
        Plain.to_string(&shown)
    }

    /// the types of the expression definitions of `module`, printed
    fn types(module: &kir::Module) -> Vec<Option<String>> {
        (module.exprs().iter())
            .map(|def| def.ty().map(|ty| shown(module, ty)))
            .collect()
    }

    #[test]
    fn types_filled_from_the_bodies() {
        assert_eq!(
            infer("type T := char.\ndef a := 1.\ndef b := a.\ndef c := ('x' : T).\ndef d := c."),
            "module input_1@0\n\n(* --- types --- *)\ntype T@0.0 := char\n\n(* --- expressions --- *)\n\
             def a@0.0 : nat := 1\ndef b@0.1 : nat := a@0.0\n\
             def c@0.2 : T@0.0 := ('x' : T@0.0)\ndef d@0.3 : T@0.0 := c@0.2\n\n(* --- commands --- *)\n\
             define T@0.0\ndefine a@0.0\ndefine b@0.1\ndefine c@0.2\ndefine d@0.3"
        );
    }

    #[test]
    fn a_written_type_kept() {
        assert_eq!(
            infer("type T := bool.\ndef a : T := true.\ndef b := a."),
            "module input_1@0\n\n(* --- types --- *)\ntype T@0.0 := bool\n\n(* --- expressions --- *)\n\
             def a@0.0 : T@0.0 := true\ndef b@0.1 : T@0.0 := a@0.0\n\n(* --- commands --- *)\n\
             define T@0.0\ndefine a@0.0\ndefine b@0.1"
        );
    }

    #[test]
    fn the_type_of_a_previous_module() {
        let (mut scope, mut env) = (resolution::Env::default(), Env::default());
        let previous = inferred(
            &mut scope,
            &mut env,
            1,
            "type T := bool.\ndef a := (true : T).",
        );
        let module = inferred(&mut scope, &mut env, 2, "def b := a.");
        // the type of `a`, as written there
        assert!(module.exprs()[0].ty().is_some());
        assert_eq!(module.exprs()[0].ty(), previous.exprs()[0].ty());
    }

    #[test]
    fn a_use_of_a_previous_module_printed_with_its_id() {
        let (mut scope, mut env) = (resolution::Env::default(), Env::default());
        inferred(
            &mut scope,
            &mut env,
            1,
            "type T := bool.\ndef a : T := true.",
        );
        let module = inferred(&mut scope, &mut env, 2, "def b := a.");
        // the names of the previous module taken from the env
        let shown = Plain.to_string(&In {
            value: &module,
            names: &scope,
        });
        assert!(shown.contains("def b@1.0 : T@0.0 := a@0.0"), "{shown}");
    }

    #[test]
    fn an_expression_definition_inferred() {
        let module = resolved("def a : bool := true.\ndef b := a.");
        let [a, b] = module.exprs() else {
            panic!("two definitions")
        };
        let env = Env::default();
        // its written type
        let ty = a.infer(&env).map(|ty| shown(&module, &ty));
        assert_eq!(ty.as_deref(), Some("bool"));
        // `a` not declared in `env`: unchanged by the inference of `a`
        assert_eq!(b.infer(&env), None);
        let mut sub = env.sub();
        sub.declare(a.id(), a.ty().expect("written").clone());
        let ty = b.infer(&sub).map(|ty| shown(&module, &ty));
        assert_eq!(ty.as_deref(), Some("bool"));
    }

    #[test]
    fn a_module_leaves_its_env_unchanged() {
        let env = Env::default();
        let module = resolved("def a := true.\ndef b := a.").infer(&env);
        assert_eq!(types(&module), [Some("bool".into()), Some("bool".into())]);
        // its definitions declared in a sub env only
        assert!(
            module
                .exprs()
                .iter()
                .all(|def| env.expr(def.id()).is_none())
        );
    }

    #[test]
    fn a_sub_env_sees_its_parent() {
        let module = resolved("def a : bool := true.\ndef b : char := 'x'.");
        let [a, b] = module.exprs() else {
            panic!("two definitions")
        };
        let (bool_, char_) = (a.ty().expect("written"), b.ty().expect("written"));
        let mut env = Env::default();
        env.declare(a.id(), bool_.clone());
        let mut sub = env.sub();
        sub.declare(b.id(), char_.clone());
        // the parent seen, a declaration of the sub env shadows it
        assert_eq!(sub.expr(a.id()), Some(bool_));
        sub.declare(a.id(), char_.clone());
        assert_eq!(sub.expr(a.id()), Some(char_));
        // the parent unchanged
        assert_eq!(env.expr(a.id()), Some(bool_));
        assert_eq!(env.expr(b.id()), None);
    }

    #[test]
    fn a_forward_use_inferred_first() {
        assert_eq!(
            show(&forward("def a := b.\ndef b := 1.")),
            "module m@0\n\n(* --- types --- *)\n\n(* --- expressions --- *)\ndef b@0.0 : nat := 1\ndef a@0.1 : nat := b@0.0\n\n(* --- commands --- *)\ndefine a@0.1\ndefine b@0.0"
        );
    }

    #[test]
    fn a_type_left_empty() {
        // a body in error
        assert_eq!(
            types(&forward("def a := x.\ndef b := 1.")),
            [None, Some("nat".into())]
        );
        // a cycle
        assert_eq!(types(&forward("def a := b.\ndef b := a.")), [None, None]);
    }
}
