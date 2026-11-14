//! `sir` → `kir`, for every file of a project (files, TUI inputs), the first
//! pass between them: each file makes a module; every expression and type
//! definition gets an id (`ExprId`, `TypeId`: its module and its index in
//! it), and every use is resolved to the definition it refers to, in a
//! `Scope`, by the mode each node picks for its parts: `ResolveShadowed`, the
//! last one with that name before it, in this module or a previous one;
//! `ResolveForward`, the one of the node, wherever it is, or else the last
//! one before it. A node may resolve a part in the other mode (a `let`).

mod env;
mod error;
mod resolving;
pub use env::Scope;
pub use resolving::Declared;

use errors::{Errors, Partial};

type Result<T> = std::result::Result<T, Errors>;

/// what a node does around its content, in both modes: `open` before it
/// (a module to build), `close` after it, with what it gives
pub trait Resolve<T> {
    /// what the content of the node gives to `close`
    type Defined;

    /// what the node opens in `scope` before its content
    fn open(&self, scope: &mut Scope);

    /// the node, its content `defined` in `scope`, with every error
    fn close(&self, scope: &mut Scope, defined: Partial<Self::Defined>) -> Partial<T>;
}

/// `sir` → `kir`, every definition of the node in scope before its content:
/// a name is defined once in it (`.scod`)
pub trait ResolveForward<T>: Resolve<T> {
    /// what `declare` gives to `define`
    type Declared;

    /// every definition of the content declared by the node itself, not by
    /// its parts: an id, its name in scope
    fn declare(&self, scope: &mut Scope) -> Partial<Self::Declared>;

    /// the content, declared, defined: each part resolved, in the mode the
    /// node picks for it
    fn define(&self, scope: &mut Scope, declared: Self::Declared) -> Partial<Self::Defined>;

    /// the node opened, declared, defined then closed in a new level of
    /// `scope`, with every error; the caller keeps a module (`Scope::keep`)
    fn resolve_forward(&self, scope: &Scope) -> Partial<T> {
        scope.sub(|scope| {
            self.open(scope);
            let defined = (self.declare(scope)).and_then(|declared| self.define(scope, declared));
            self.close(scope, defined)
        })
    }
}

/// `sir` → `kir` in source order: each definition in scope after it, its
/// body sees the previous one of its name (`.snbx`, the TUI)
pub trait ResolveShadowed<T>: Resolve<T> {
    /// the content declared and defined one part after the other, each
    /// part resolved
    fn define_shadowed(&self, scope: &mut Scope) -> Partial<Self::Defined>;

    /// the node opened, defined then closed in a new level of `scope`, with
    /// every error; the caller keeps a module (`Scope::keep`)
    fn resolve_shadowed(&self, scope: &Scope) -> Partial<T> {
        scope.sub(|scope| {
            self.open(scope);
            let defined = self.define_shadowed(scope);
            self.close(scope, defined)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Lexing as _;
    use crate::lowering::Lowering as _;
    use crate::parsing::Parsing as _;
    use ir::kir::{Documented as _, Named as _, NamedStore as _};
    use ir::location::{SourceId, Span, Spanned as _};
    use ir::{kir, sir};
    use std::ops::Range;
    use std::path::PathBuf;

    /// a module resolved, even with errors, and its errors
    struct Resolved {
        value: kir::Module,
        errors: Errors,
    }

    impl Resolved {
        fn is_ok(&self) -> bool {
            self.errors.is_empty()
        }
    }

    /// how a file is resolved, in a level of the scope
    type Mode = fn(&sir::File, &mut Scope) -> Partial<kir::Module>;

    const SHADOWED: Mode = |file, scope| {
        file.open(scope);
        let defined = file.define_shadowed(scope);
        file.close(scope, defined)
    };
    const FORWARD: Mode = |file, scope| {
        file.open(scope);
        let defined = (file.declare(scope)).and_then(|declared| file.define(scope, declared));
        file.close(scope, defined)
    };

    /// lex, parse, lower and resolve `src`, a file of `source`, in `mode`,
    /// after the modules of `scope`; `scope` keeps the new module only
    /// without error
    fn resolve_in(scope: &mut Scope, mode: Mode, source: SourceId, src: &str) -> Resolved {
        let file = lowered(source, src);
        let Partial { value, errors } = scope.sub(|level| mode(&file, level));
        if errors.is_empty() {
            scope.keep(value.clone());
        }
        Resolved { value, errors }
    }

    /// `src`, a file of `source`, lexed, parsed and lowered
    fn lowered(source: SourceId, src: &str) -> sir::File {
        src.lex(source)
            .and_then(|tokens| tokens.parse())
            .into_result()
            .map(|pir| pir.lower())
            .unwrap_or_else(|_| panic!("lexing or parsing error in {src}"))
    }

    #[test]
    fn the_file_resolved_in_a_new_module_kept_by_the_caller() {
        let mut env = Scope::default();
        let module = lowered(SourceId::File("a.snbx".into()), "Def a := 1.")
            .resolve_shadowed(&env)
            .into_result()
            .expect("no error");
        // `resolve` reads `env` only
        assert_eq!(env.count(), 0);
        env.keep(module);
        assert_eq!(env.count(), 1);
        // the next file sees `a`, in a new module
        let next = lowered(SourceId::File("b.snbx".into()), "Eval a.")
            .resolve_shadowed(&env)
            .into_result()
            .expect("no error");
        assert_eq!(next.id(), kir::ModuleId(1));
    }

    /// `src` resolved alone, without error
    fn resolve(src: &str) -> kir::Module {
        let resolved = resolve_in(
            &mut Scope::default(),
            SHADOWED,
            SourceId::File("test.snbx".into()),
            src,
        );
        assert!(
            resolved.is_ok(),
            "{} errors in {src}",
            resolved.errors.len()
        );
        resolved.value
    }

    /// `src` resolved alone in forward: the module, and its error codes
    fn forward(src: &str) -> (kir::Module, Vec<i32>) {
        let resolved = resolve_in(
            &mut Scope::default(),
            FORWARD,
            SourceId::File("test.snbx".into()),
            src,
        );
        let codes = (&resolved.errors)
            .into_iter()
            .map(|err| err.code())
            .collect();
        (resolved.value, codes)
    }

    /// the errors of `src` resolved alone
    fn errors(src: &str) -> Errors {
        resolve_in(
            &mut Scope::default(),
            SHADOWED,
            SourceId::File("test.snbx".into()),
            src,
        )
        .errors
    }

    /// the expression definition `item` of `module`: the ids are made by
    /// `kir` only
    fn expr_id(module: &kir::Module, item: usize) -> kir::ExprId {
        module.exprs()[item].id()
    }

    /// the type definition `item` of `module`
    fn type_id(module: &kir::Module, item: usize) -> kir::TypeId {
        module.types()[item].id()
    }

    /// the span `range`
    fn span(range: Range<usize>) -> Span {
        Span::new(range.start, range.end)
    }

    /// a use at `range`, resolved to `id`
    fn reference<I>(id: I, range: Range<usize>) -> kir::Node<I> {
        kir::Node {
            value: id,
            span: span(range),
        }
    }

    /// a use of `id` at `range`
    fn var(id: kir::ExprId, range: Range<usize>) -> kir::Expression {
        kir::Expression::variable(&Any, reference(id, range))
    }

    /// a use of the expression definition `item` of `module`, at `range`
    fn var_e(module: &kir::Module, item: usize, range: Range<usize>) -> kir::Expression {
        var(expr_id(module, item), range)
    }

    /// a scope of every type: the expected uses are checked by the tests
    struct Any;

    impl kir::Scope<kir::TypeId> for Any {
        fn has(&self, _: kir::TypeId) -> bool {
            true
        }
    }

    impl kir::Scope<kir::ExprId> for Any {
        fn has(&self, _: kir::ExprId) -> bool {
            true
        }
    }

    /// the expression of the command `index` of `module`, an `Eval` or a
    /// `TypeOf`: the body of its definition of a fresh name
    fn evaluated(module: &kir::Module, index: usize) -> Option<&kir::Expression> {
        match module.commands()[index].kind() {
            kir::CommandKind::Eval(id) | kir::CommandKind::TypeOf(id) => module[*id].body(),
            _ => None,
        }
    }

    /// a use of the type definition `item` of `module`, at `range`
    fn var_t(module: &kir::Module, item: usize, range: Range<usize>) -> kir::Type {
        kir::Type::variable(&Any, reference(type_id(module, item), range))
    }

    #[test]
    fn uses_resolved_to_their_definition() {
        type Evaluated = fn(&kir::Module) -> kir::Expression;
        let cases: [(&str, Evaluated); 2] = [
            ("Def x := 1.\nEval x.", |m| var_e(m, 0, 17..18)),
            ("Type T := nat.\nDef x := 1.\nEval x : T.", |m| {
                kir::Expression::typed(var_e(m, 0, 32..33), var_t(m, 0, 36..37))
            }),
        ];
        for (src, expected) in cases {
            let module = resolve(src);
            let last = module.commands().len() - 1;
            assert_eq!(evaluated(&module, last), Some(&expected(&module)), "{src}");
        }
        type Expected = fn(&kir::Module) -> kir::CommandKind;
        let cases: [(&str, Expected); 2] = [
            // `help` takes both kinds
            ("Def x := 1.\nHelp x.", |m| {
                kir::CommandKind::HelpExpr(reference(expr_id(m, 0), 17..18))
            }),
            ("Type T := nat.\nHelp T.", |m| {
                kir::CommandKind::HelpType(reference(type_id(m, 0), 20..21))
            }),
        ];
        for (src, expected) in cases {
            let module = resolve(src);
            let last = module.commands().last().expect("a command");
            assert_eq!(last.kind(), &expected(&module), "{src}");
        }
    }

    #[test]
    fn ids_per_kind() {
        let module = resolve("Type T := nat.\nDef x := 1.\nType U := nat.\nDef y := 2.");
        let m = &module;
        let names = [
            module.name_of(type_id(m, 0)),
            module.name_of(type_id(m, 1)),
            module.name_of(expr_id(m, 0)),
            module.name_of(expr_id(m, 1)),
        ];
        let ids: Vec<_> = [type_id(m, 0), type_id(m, 1)]
            .map(|id| id.to_string())
            .into();
        assert_eq!(ids, ["0.0", "0.1"]);
        assert_eq!(names, ["T", "U", "x", "y"]);
        // each definition placed in the commands
        let defines: Vec<_> = (module.commands().iter())
            .map(|cmd| cmd.kind().clone())
            .collect();
        assert_eq!(
            defines,
            [
                kir::CommandKind::DefineType(type_id(m, 0)),
                kir::CommandKind::DefineExpr(expr_id(m, 0)),
                kir::CommandKind::DefineType(type_id(m, 1)),
                kir::CommandKind::DefineExpr(expr_id(m, 1)),
            ]
        );
    }

    #[test]
    fn definitions_with_their_documentation() {
        let module = resolve(
            "(** the answer *)\nDef a := 42.\n(* not a doc *)\nType T := nat.\n(** a type *)\nType U := nat.",
        );
        let a = &module[expr_id(&module, 0)];
        assert_eq!((a.name(), a.name_span()), ("a", span(22..23)));
        assert_eq!(a.span(), span(22..29));
        assert_eq!(a.doc(), &vec!["the answer".to_string()].into());
        assert!(module[type_id(&module, 0)].doc().is_empty());
        assert_eq!(
            module[type_id(&module, 1)].doc(),
            &vec!["a type".to_string()].into()
        );
    }

    #[test]
    fn redefinition_gets_a_new_id() {
        // the body of the second `a` refers to the first one
        let module = resolve("Def a := 1.\nDef a := a.\nEval a.");
        let m = &module;
        assert_eq!(
            module.commands()[1].kind(),
            &kir::CommandKind::DefineExpr(expr_id(m, 1))
        );
        let second = &module[expr_id(m, 1)];
        assert_eq!(second.name_span(), span(16..17));
        assert_eq!(second.body(), Some(&var_e(m, 0, 21..22)));
        assert_eq!(evaluated(&module, 2), Some(&var_e(m, 1, 29..30)));
    }

    #[test]
    fn errors_of_names() {
        let cases: [(&str, &[i32]); 8] = [
            // unknown
            ("Eval x.", &[301]),
            ("Help y.", &[301]),
            ("Def a : U := 1 : V.", &[301, 301]),
            // a use before its definition
            ("Eval a.\nDef a := 1.", &[301]),
            // one namespace: a name of the wrong kind
            ("Type T := nat.\nEval T.", &[303]),
            ("Def a := 1.\nDef b : a := 1.", &[303]),
            // the last definition of `N` is an expression
            ("Type N := nat.\nDef N := 1.\nDef x : N := 2.", &[303]),
            ("Def a := 1.\nType a := nat.\nEval a.", &[303]),
        ];
        for (src, codes) in cases {
            let found: Vec<_> = (&errors(src)).into_iter().map(|err| err.code()).collect();
            assert_eq!(found, codes, "{src}");
        }
    }

    #[test]
    fn wrong_kind_says_what_the_name_is() {
        let text = format!("{:?}", errors("Type T := nat.\nEval T."));
        assert!(text.contains("is a type, used as an expression"), "{text}");
        let text = format!("{:?}", errors("Def a := 1.\nDef b : a := 1."));
        assert!(text.contains("is an expression, used as a type"), "{text}");
    }

    #[test]
    fn definition_with_a_wrong_type_keeps_its_body() {
        // `a` is no type: the error is given, the type of `b` is an error node
        let resolved = resolve_in(
            &mut Scope::default(),
            SHADOWED,
            SourceId::File("test.snbx".into()),
            "Def a := 1.\nDef b : a := 2.",
        );
        let codes: Vec<_> = (&resolved.errors)
            .into_iter()
            .map(|err| err.code())
            .collect();
        assert_eq!(codes, [303]);
        let m = &resolved.value;
        let b = &m[expr_id(m, 1)];
        assert!(b.body().is_some());
        assert_eq!(b.ty(), Some(&kir::Type::error(Span::new(20, 21))));
    }

    #[test]
    fn recovery_of_a_definition_or_a_command() {
        let replaced = "the name is replaced by an error, not checked further";
        let cases = [
            ("Def a := x.", replaced),
            ("Type T := U.", replaced),
            ("Eval x.", replaced),
            ("Help x.", "the command is left out"),
        ];
        for (src, recovery) in cases {
            let text = format!("{:?}", errors(src));
            assert!(text.contains(recovery), "{src}: {text}");
        }
    }

    #[test]
    fn a_name_in_error_replaced_without_cascade() {
        let resolved = resolve_in(
            &mut Scope::default(),
            SHADOWED,
            SourceId::File("test.snbx".into()),
            "Def a := x.\nType T := U.\nEval a.\nEval 1 : T.",
        );
        assert_eq!(resolved.errors.len(), 2);
        // the broken definitions keep their id, their place, and their body
        // with an error node for the name
        let m = &resolved.value;
        let kinds: Vec<_> = m.commands().iter().map(kir::Command::kind).collect();
        assert_eq!(
            kinds[..2],
            [
                &kir::CommandKind::DefineExpr(expr_id(m, 0)),
                &kir::CommandKind::DefineType(type_id(m, 0))
            ]
        );
        assert_eq!(kinds.len(), 4);
        assert_eq!(
            m[expr_id(m, 0)].body(),
            Some(&kir::Expression::error(Span::new(9, 10)))
        );
        assert_eq!(
            m[type_id(m, 0)].ty(),
            Some(&kir::Type::error(Span::new(22, 23)))
        );
    }

    #[test]
    fn shadowed_help_shows_the_definition_in_force() {
        let module = resolve("Def a := 1.\nHelp a.\nType a := nat.\nHelp a.");
        let kinds: Vec<_> = module.commands().iter().map(kir::Command::kind).collect();
        assert_eq!(
            kinds[1],
            &kir::CommandKind::HelpExpr(reference(expr_id(&module, 0), 17..18))
        );
        assert_eq!(
            kinds[3],
            &kir::CommandKind::HelpType(reference(type_id(&module, 0), 40..41))
        );
    }

    #[test]
    fn forward_references() {
        // a use before its definition, of an expression and of a type
        let (m, codes) = forward("Eval a.\nDef a := b.\nDef b : T := 1.\nType T := nat.");
        assert_eq!(codes, []);
        assert_eq!(evaluated(&m, 0), Some(&var_e(&m, 0, 5..6)));
        assert_eq!(m[expr_id(&m, 0)].body(), Some(&var_e(&m, 1, 17..18)));
        assert_eq!(m[expr_id(&m, 1)].ty(), Some(&var_t(&m, 0, 28..29)));
        // the definitions placed in source order
        let defines: Vec<_> = m.commands()[1..].iter().map(kir::Command::kind).collect();
        assert_eq!(
            defines,
            [
                &kir::CommandKind::DefineExpr(expr_id(&m, 0)),
                &kir::CommandKind::DefineExpr(expr_id(&m, 1)),
                &kir::CommandKind::DefineType(type_id(&m, 0)),
            ]
        );
    }

    #[test]
    fn forward_name_defined_once() {
        // every use refers to the first; the second is not resolved: it
        // stays declared, without body, its command left out
        let (m, codes) = forward("Eval a.\nDef a := 1.\nDef a := 2.\nEval a.");
        assert_eq!(codes, [304]);
        assert_eq!(m.commands().len(), 4);
        assert_eq!(evaluated(&m, 0), Some(&var_e(&m, 0, 5..6)));
        let kir::CommandKind::LeftOut(left_out) = m.commands()[2].kind() else {
            panic!("the second definition left out");
        };
        assert_eq!(left_out.span, Span::new(20, 31));
        assert_eq!(evaluated(&m, 3), Some(&var_e(&m, 0, 37..38)));
        assert_eq!(m[expr_id(&m, 1)].body(), None);
        // whatever its kind
        let (m, codes) = forward("Def a := 1.\nType a := nat.\nType T := a.");
        assert_eq!(codes, [304, 303]);
        assert_eq!(m[type_id(&m, 0)].ty(), None);
        let text = format!("{:?}", forward_errors("Def a := 1.\nDef a := 2."));
        assert!(text.contains("is already defined in this file"), "{text}");
    }

    #[test]
    fn a_help_of_no_definition_left_out() {
        let resolved = resolve_in(
            &mut Scope::default(),
            SHADOWED,
            SourceId::File("test.snbx".into()),
            "Help x.\nEval 1.",
        );
        assert_eq!(resolved.errors.len(), 1);
        let m = &resolved.value;
        assert_eq!(m.commands().len(), 2);
        let shown = kir::In { value: m, names: m };
        assert_eq!(
            pp::Pretty::make_string(&shown, &pp::Theme::default()),
            "(* left out *) Help x.\nEval 1."
        );
    }

    #[test]
    fn forward_cycle() {
        // a use before its definition is not a cycle
        assert_eq!(forward("Def a := b.\nDef b := 1.").1, []);
        assert_eq!(forward("Def a := b.\nDef b := a.").1, [305]);
        assert_eq!(
            forward("Def a : T := 1.\nType T := U.\nType U := T.").1,
            [305]
        );
        // itself
        assert_eq!(forward("Def a := (a : nat).").1, [305]);
        let errors = forward_errors("Def c := a.\nDef a := b.\nDef b := a.");
        let error = errors.into_iter().next().expect("the cycle");
        assert_eq!(error.span(), Span::new(16, 17));
        let text = format!("{error:?}");
        assert!(text.contains("each one uses the next"), "{text}");
    }

    /// the errors of `src` resolved alone in forward
    fn forward_errors(src: &str) -> Errors {
        resolve_in(
            &mut Scope::default(),
            FORWARD,
            SourceId::File("test.snbx".into()),
            src,
        )
        .errors
    }

    #[test]
    fn forward_shadows_a_previous_module() {
        let mut resolver = Scope::default();
        let first = resolve_in(
            &mut resolver,
            SHADOWED,
            SourceId::File("test.snbx".into()),
            "Def a := 1.\nDef b := 2.",
        )
        .value;
        let second = resolve_in(
            &mut resolver,
            FORWARD,
            SourceId::Url("input 1".into()),
            "Eval a.\nEval b.\nDef a := 3.",
        );
        assert!(second.is_ok());
        let m = &second.value;
        // `a` of this file, even before it; `b` of the previous module
        assert_eq!(evaluated(m, 0), Some(&var_e(m, 0, 5..6)));
        assert_eq!(evaluated(m, 1), Some(&var(expr_id(&first, 1), 13..14)));
    }

    #[test]
    fn resolve_forward_or_shadowed_over_the_same_scope() {
        let mut scope = Scope::default();
        let file = |src| lowered(SourceId::File("test.snbx".into()), src);
        scope.keep(
            file("Def a := 1.")
                .resolve_shadowed(&scope)
                .into_result()
                .expect("no error"),
        );
        // `a` of the previous module, then a use before its definition
        assert!(file("Eval a.").resolve_shadowed(&scope).is_ok());
        assert!(
            !file("Eval b.\nDef b := a.")
                .resolve_shadowed(&scope)
                .is_ok()
        );
        let second = file("Eval b.\nDef b := a.")
            .resolve_forward(&scope)
            .into_result()
            .expect("no error");
        assert_eq!(second.id(), kir::ModuleId(1));
    }

    #[test]
    fn a_file_makes_a_module() {
        let source = SourceId::File(PathBuf::from("dir/answer.st"));
        let module = resolve_in(
            &mut Scope::default(),
            SHADOWED,
            source,
            "(** m *)\n\nDef a := 42.",
        )
        .value;
        assert_eq!(module.name(), "answer");
        assert_eq!(module.doc(), &vec!["m".to_string()].into());
    }

    #[test]
    fn a_module_is_defined_even_with_errors() {
        let resolved = |src| {
            resolve_in(
                &mut Scope::default(),
                SHADOWED,
                SourceId::File("test.snbx".into()),
                src,
            )
        };
        let failed = resolved("Eval x.");
        assert_eq!(failed.errors.len(), 1);
        assert!(failed.value.is_defined());
        assert_eq!(failed.value.commands().len(), 1);
        assert!(resolved("Eval 1.").value.is_defined());
    }

    #[test]
    fn previous_modules_put_their_last_definitions_in_scope() {
        let mut resolver = Scope::default();
        let input = SourceId::Tui;
        let first = resolve_in(
            &mut resolver,
            SHADOWED,
            input(0),
            "Def T := 1.\nType T := nat.",
        );
        assert!(first.is_ok());
        // with errors: not defined, its names not in scope
        assert!(!resolve_in(&mut resolver, SHADOWED, input(1), "Def c := x.").is_ok());
        let codes = |n, src| {
            let resolved = resolve_in(&mut resolver.clone(), SHADOWED, input(n), src);
            let codes: Vec<_> = (&resolved.errors).into_iter().map(|e| e.code()).collect();
            codes
        };
        // `T` is a type now, `c` was never defined
        assert_eq!(codes(2, "Eval T."), [303]);
        assert_eq!(codes(3, "Eval c."), [301]);
        assert!(codes(4, "Def x : T := 1.").is_empty());
    }

    #[test]
    fn the_project_grows_with_each_file() {
        let mut resolver = Scope::default();
        let file = SourceId::File(PathBuf::from("first.st"));
        let first = resolve_in(&mut resolver, SHADOWED, file, "Def a := 1.");
        // inputs of the TUI: a module each, importing the previous ones
        let input = SourceId::Tui;
        let second = resolve_in(&mut resolver, SHADOWED, input(1), "Def b := a.");
        let third = resolve_in(&mut resolver, SHADOWED, input(2), "Def b := 2.\nEval b.");

        assert!(first.is_ok() && second.is_ok() && third.is_ok());
        // a module per input
        assert_ne!(second.value.id(), third.value.id());
        // each file makes a module: `b` is the first definition of the second
        let (a, b) = (expr_id(&first.value, 0), expr_id(&second.value, 0));
        assert_eq!((a.to_string(), b.to_string()), ("0.0".into(), "1.0".into()));
        assert_eq!(second.value.name_of(b), "b");
        assert_eq!(second.value[b].body(), Some(&var(a, 9..10)));
        // a redefinition in a later input: the earlier id stays valid
        let b2 = expr_id(&third.value, 0);
        assert_eq!(b2.to_string(), "2.0");
        assert_eq!(third.value.name_of(b2), "b");
        assert_eq!(evaluated(&third.value, 1), Some(&var(b2, 17..18)));
    }
}
