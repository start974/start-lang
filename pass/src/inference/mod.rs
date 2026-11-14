//! `kir` → `kir`: every expression definition without a written type gets
//! the type of its body, in the order of the dependency graph (a definition
//! after the ones it uses); a type it cannot find (a body with an error)
//! stays empty, the type checking gives the error. Each node infers its content,
//! in an `Env` that learns the type of each definition.

mod env;
mod inferring;
pub use env::Env;

/// `kir` → `kir`, on each node: `kir.infer(&mut env)`; `env` learns the
/// type of every definition inferred, the next modules use it
pub trait Inferring {
    /// what the node gives: the module typed, the type of a definition or of
    /// an expression
    type Output;

    /// infer `self` in `env`
    fn infer(self, env: &mut Env) -> Self::Output;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Lexing as _;
    use crate::lowering::Lowering as _;
    use crate::parsing::Parsing as _;
    use crate::resolution::{self, ResolveForward as _, ResolveShadowed as _};
    use ir::kir;
    use ir::location::SourceId;
    use pp::pretty::{Pretty as _, Theme};

    /// `src`, a file of `source`, lexed, parsed and lowered
    fn lowered(source: SourceId, src: &str) -> ir::sir::File {
        src.lex(source)
            .and_then(|tokens| tokens.parse())
            .into_result()
            .map(|pir| pir.lower())
            .unwrap_or_else(|_| panic!("lexing or parsing error in {src}"))
    }

    /// `module` printed
    fn show(module: &kir::Module) -> String {
        let shown = kir::In {
            value: module,
            names: module,
        };
        shown.make_string(&Theme::default())
    }

    /// `src`, the input `n`, resolved after `scope`, inferred in `env`, then
    /// kept in `scope`
    fn inferred(scope: &mut resolution::Env, env: &mut Env, n: usize, src: &str) -> kir::Module {
        let module = lowered(SourceId::Tui(n), src)
            .resolve_shadowed(scope)
            .into_result()
            .expect("no resolution error")
            .infer(env);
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

    /// `src`, a `Forward` file, resolved (with its errors), not inferred
    fn resolved(src: &str) -> kir::Module {
        lowered(SourceId::File("m.scod".into()), src)
            .resolve_forward(&resolution::Env::default())
            .value
    }

    /// `src`, a `Forward` file, resolved (with its errors) and inferred
    fn forward(src: &str) -> kir::Module {
        resolved(src).infer(&mut Env::default())
    }

    /// `ty`, a type of `module`, printed
    fn shown(module: &kir::Module, ty: &kir::Type) -> String {
        let shown = kir::In {
            value: ty,
            names: module,
        };
        shown.make_string(&Theme::default())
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
            infer("Type T := char.\nDef a := 1.\nDef b := a.\nDef c := ('x' : T).\nDef d := c."),
            "Type T@0.0 := char.\nDefinition a@0.0 : nat := 1.\n\
             Definition b@0.1 : nat := a@0.0.\nDefinition c@0.2 : T@0.0 := ('x' : T@0.0).\n\
             Definition d@0.3 : T@0.0 := c@0.2."
        );
    }

    #[test]
    fn a_written_type_kept() {
        assert_eq!(
            infer("Type T := bool.\nDef a : T := true.\nDef b := a."),
            "Type T@0.0 := bool.\nDefinition a@0.0 : T@0.0 := true.\n\
             Definition b@0.1 : T@0.0 := a@0.0."
        );
    }

    #[test]
    fn the_type_of_a_previous_module() {
        let (mut scope, mut env) = (resolution::Env::default(), Env::default());
        let previous = inferred(
            &mut scope,
            &mut env,
            1,
            "Type T := bool.\nDef a := (true : T).",
        );
        let module = inferred(&mut scope, &mut env, 2, "Def b := a.");
        // the type of `a`, as written there
        assert!(module.exprs()[0].ty().is_some());
        assert_eq!(module.exprs()[0].ty(), previous.exprs()[0].ty());
    }

    #[test]
    fn an_expression_definition_inferred() {
        let module = resolved("Def a : bool := true.\nDef b := a.");
        let mut env = Env::default();
        let [a, b] = module.exprs() else {
            panic!("two definitions")
        };
        // `a` not inferred yet
        assert_eq!(b.infer(&mut env), None);
        // its written type, learnt by `env`
        let ty = a.infer(&mut env).map(|ty| shown(&module, &ty));
        assert_eq!(ty.as_deref(), Some("bool"));
        let ty = b.infer(&mut env).map(|ty| shown(&module, &ty));
        assert_eq!(ty.as_deref(), Some("bool"));
    }

    #[test]
    fn a_forward_use_inferred_first() {
        assert_eq!(
            show(&forward("Def a := b.\nDef b := 1.")),
            "Definition a@0.0 : nat := b@0.1.\nDefinition b@0.1 : nat := 1."
        );
    }

    #[test]
    fn a_type_left_empty() {
        // a body in error
        assert_eq!(
            types(&forward("Def a := x.\nDef b := 1.")),
            [None, Some("nat".into())]
        );
        // a cycle
        assert_eq!(types(&forward("Def a := b.\nDef b := a.")), [None, None]);
    }
}
