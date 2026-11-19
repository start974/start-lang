//! `sir` → `kir`, for every file of a project (files, TUI inputs): each file
//! makes a module. First the dependency graph of the file on its `sir`
//! (`Graph`): a vertex per definition, the target of each use of a name, in
//! the scope of the kind of the file (`FileKind`); then its order, each definition after the
//! ones it uses; then the `kir` built from both, its definitions declared in
//! that order: the order of their ids.

mod building;
mod env;
mod error;
mod graph;
pub use env::Env;
pub use error::Error;
pub use graph::{Def, Graph, Target, Vertex};

use diagnostic::Partial;
use ir::{kir, sir};

/// `sir` → `kir`: `file.resolve(&env)`; `env` is unchanged, keeping the
/// module for the next files is up to the caller (`Env::keep`)
pub trait Resolving {
    /// the module of `self`, the next one of `env`, its names in the scope
    /// of its kind; even with errors, every error
    fn resolve(&self, env: &Env) -> Partial<kir::Module, Error>;
}

impl Resolving for sir::File {
    fn resolve(&self, env: &Env) -> Partial<kir::Module, Error> {
        Graph::new(self, env).and_then(|graph| {
            (graph.order()).map(|order| building::module(self, &graph, order, env))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Lexing as _;
    use crate::lowering::Lowering as _;
    use crate::parsing::Parsing as _;
    use diagnostic::Diagnostic as _;
    use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
    use ir::kir::{Documented as _, Named as _, NamedStore as _};
    use ir::location::{FileKind, SourceId, Span, Spanned as _};
    use std::ops::Range;
    use std::path::PathBuf;

    /// a module resolved, even with errors, and its errors
    struct Resolved {
        value: kir::Module,
        errors: Vec<Error>,
    }

    impl Resolved {
        fn is_ok(&self) -> bool {
            self.errors.is_empty()
        }
    }

    const SANDBOX: FileKind = FileKind::Sandbox;
    const CODE: FileKind = FileKind::Code;

    /// lex, parse, lower and resolve `src`, a file of `source`, of `kind`,
    /// after the modules of `env`; `env` keeps the new module only
    /// without error
    fn resolve_in(env: &mut Env, kind: FileKind, source: SourceId, src: &str) -> Resolved {
        let file = lowered(source, kind, src);
        let Partial { value, errors } = file.resolve(env);
        if errors.is_empty() {
            env.keep(value.clone());
        }
        Resolved { value, errors }
    }

    /// `src`, a file of `source`, of `kind`, lexed, parsed and lowered
    fn lowered(source: SourceId, kind: FileKind, src: &str) -> sir::File {
        src.lex(source, kind)
            .map_errors(crate::Error::from)
            .and_then(|tokens| tokens.parse())
            .and_then(|pir| pir.lower())
            .into_result()
            .unwrap_or_else(|_| panic!("lexing or parsing error in {src}"))
    }

    #[test]
    fn the_file_resolved_in_a_new_module_kept_by_the_caller() {
        let mut env = Env::default();
        let module = lowered(SourceId::File("a.snbx".into()), SANDBOX, "def a := 1.")
            .resolve(&env)
            .into_result()
            .expect("no error");
        // `resolve` reads `env` only
        assert_eq!(env.count(), 0);
        env.keep(module);
        assert_eq!(env.count(), 1);
        // the next file sees `a`, in a new module
        let next = lowered(SourceId::File("b.snbx".into()), SANDBOX, "#eval a.")
            .resolve(&env)
            .into_result()
            .expect("no error");
        assert_eq!(next.id(), kir::ModuleId(1));
    }

    /// `src` resolved alone, without error
    fn resolve(src: &str) -> kir::Module {
        let resolved = resolve_in(
            &mut Env::default(),
            SANDBOX,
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
            &mut Env::default(),
            CODE,
            SourceId::File("test.snbx".into()),
            src,
        );
        let codes = (&resolved.errors)
            .into_iter()
            .map(|err| err.code())
            .collect();
        (resolved.value, codes)
    }

    /// the text and the recovery of each error of `errs`, as written
    fn shown(errs: &[Error]) -> String {
        errs.iter()
            .map(|err| {
                let text = Plain::default().message(&err.text(), Part::Text);
                format!(
                    "{text} {}\n",
                    Plain::default().message(&err.recovery(), Part::Note)
                )
            })
            .collect()
    }

    /// the errors of `src` resolved alone
    fn errors(src: &str) -> Vec<Error> {
        resolve_in(
            &mut Env::default(),
            SANDBOX,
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
    fn span(range: Range<u32>) -> Span {
        Span::new(range.start, range.end)
    }

    /// a use at `range`, resolved to `id`
    fn reference<I>(id: I, range: Range<u32>) -> kir::Node<I> {
        kir::Node {
            value: id,
            span: span(range),
        }
    }

    /// a use of `id` at `range`
    fn var(id: kir::ExprId, range: Range<u32>) -> kir::Expression {
        kir::Expression::variable(&Any, reference(id, range))
    }

    /// a use of the expression definition `item` of `module`, at `range`
    fn var_e(module: &kir::Module, item: usize, range: Range<u32>) -> kir::Expression {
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
            kir::CommandKind::Eval(id) | kir::CommandKind::TypeOf(id) => Some(module[*id].body()),
            _ => None,
        }
    }

    /// a use of the type definition `item` of `module`, at `range`
    fn var_t(module: &kir::Module, item: usize, range: Range<u32>) -> kir::Type {
        kir::Type::variable(&Any, reference(type_id(module, item), range))
    }

    #[test]
    fn uses_resolved_to_their_definition() {
        type Evaluated = fn(&kir::Module) -> kir::Expression;
        let cases: [(&str, Evaluated); 2] = [
            ("def x := 1.\n#eval x.", |m| var_e(m, 0, 18..19)),
            ("type T := nat.\ndef x := 1.\n#eval x : T.", |m| {
                kir::Expression::typed(var_e(m, 0, 33..34), var_t(m, 0, 37..38))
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
            ("def x := 1.\n#help x.", |m| {
                kir::CommandKind::HelpExpr(reference(expr_id(m, 0), 18..19))
            }),
            ("type T := nat.\n#help T.", |m| {
                kir::CommandKind::HelpType(reference(type_id(m, 0), 21..22))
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
        let module = resolve("type T := nat.\ndef x := 1.\ntype U := nat.\ndef y := 2.");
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
            "(** the answer *)\ndef a := 42.\n(* not a doc *)\ntype T := nat.\n(** a type *)\ntype U := nat.",
        );
        let a = &module[expr_id(&module, 0)];
        assert_eq!((a.name(), a.span()), ("a", span(22..23)));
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
        let module = resolve("def a := 1.\ndef a := a.\n#eval a.");
        let m = &module;
        assert_eq!(
            module.commands()[1].kind(),
            &kir::CommandKind::DefineExpr(expr_id(m, 1))
        );
        let second = &module[expr_id(m, 1)];
        assert_eq!(second.span(), span(16..17));
        assert_eq!(second.body(), &var_e(m, 0, 21..22));
        assert_eq!(evaluated(&module, 2), Some(&var_e(m, 1, 30..31)));
    }

    #[test]
    fn errors_of_names() {
        let cases: [(&str, &[i32]); 8] = [
            // unknown
            ("#eval x.", &[501]),
            ("#help y.", &[501]),
            ("def a : U := 1 : V.", &[501, 501]),
            // a use before its definition
            ("#eval a.\ndef a := 1.", &[501]),
            // one namespace: a name of the wrong kind
            ("type T := nat.\n#eval T.", &[503]),
            ("def a := 1.\ndef b : a := 1.", &[503]),
            // the last definition of `N` is an expression
            ("type N := nat.\ndef N := 1.\ndef x : N := 2.", &[503]),
            ("def a := 1.\ntype a := nat.\n#eval a.", &[503]),
        ];
        for (src, codes) in cases {
            let found: Vec<_> = (&errors(src)).into_iter().map(|err| err.code()).collect();
            assert_eq!(found, codes, "{src}");
        }
    }

    #[test]
    fn wrong_kind_says_what_the_name_is() {
        let text = shown(&errors("type T := nat.\n#eval T."));
        assert!(text.contains("is a type, used as an expression"), "{text}");
        let text = shown(&errors("def a := 1.\ndef b : a := 1."));
        assert!(text.contains("is an expression, used as a type"), "{text}");
    }

    #[test]
    fn definition_with_a_wrong_type_keeps_its_body() {
        // `a` is no type: the error is given, the type of `b` is an error node
        let resolved = resolve_in(
            &mut Env::default(),
            SANDBOX,
            SourceId::File("test.snbx".into()),
            "def a := 1.\ndef b : a := 2.",
        );
        let codes: Vec<_> = (&resolved.errors)
            .into_iter()
            .map(|err| err.code())
            .collect();
        assert_eq!(codes, [503]);
        let m = &resolved.value;
        let b = &m[expr_id(m, 1)];
        assert!(matches!(b.body().kind(), kir::ExpressionKind::Constant(_)));
        assert_eq!(b.ty(), Some(&kir::Type::error(Span::new(20, 21))));
    }

    #[test]
    fn recovery_of_a_definition_or_a_command() {
        let replaced = "the name is replaced by an error, not checked further";
        let cases = [
            ("def a := x.", replaced),
            ("type T := U.", replaced),
            ("#eval x.", replaced),
            ("#help x.", "the command is left out"),
        ];
        for (src, recovery) in cases {
            let text = shown(&errors(src));
            assert!(text.contains(recovery), "{src}: {text}");
        }
    }

    #[test]
    fn a_name_in_error_replaced_without_cascade() {
        let resolved = resolve_in(
            &mut Env::default(),
            SANDBOX,
            SourceId::File("test.snbx".into()),
            "def a := x.\ntype T := U.\n#eval a.\n#eval 1 : T.",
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
            &kir::Expression::error(Span::new(9, 10))
        );
        assert_eq!(m[type_id(m, 0)].ty(), &kir::Type::error(Span::new(22, 23)));
    }

    #[test]
    fn shadowed_help_shows_the_definition_in_force() {
        let module = resolve("def a := 1.\n#help a.\ntype a := nat.\n#help a.");
        let kinds: Vec<_> = module.commands().iter().map(kir::Command::kind).collect();
        assert_eq!(
            kinds[1],
            &kir::CommandKind::HelpExpr(reference(expr_id(&module, 0), 18..19))
        );
        assert_eq!(
            kinds[3],
            &kir::CommandKind::HelpType(reference(type_id(&module, 0), 42..43))
        );
    }

    #[test]
    fn forward_references() {
        // a use before its definition, of an expression and of a type
        let (m, codes) = forward("def c := a.\ndef a := b.\ndef b : T := 1.\ntype T := nat.");
        assert_eq!(codes, []);
        // the ids in the order of the graph: `b`, then `a`, then `c`
        assert_eq!(m[expr_id(&m, 2)].body(), &var_e(&m, 1, 9..10));
        assert_eq!(m[expr_id(&m, 1)].body(), &var_e(&m, 0, 21..22));
        assert_eq!(m[expr_id(&m, 0)].ty(), Some(&var_t(&m, 0, 32..33)));
        // the definitions placed in source order
        let defines: Vec<_> = m.commands().iter().map(kir::Command::kind).collect();
        assert_eq!(
            defines,
            [
                &kir::CommandKind::DefineExpr(expr_id(&m, 2)),
                &kir::CommandKind::DefineExpr(expr_id(&m, 1)),
                &kir::CommandKind::DefineExpr(expr_id(&m, 0)),
                &kir::CommandKind::DefineType(type_id(&m, 0)),
            ]
        );
    }

    #[test]
    fn forward_name_defined_once() {
        // every use refers to the first; the second is not declared, its
        // command left out
        let (m, codes) = forward("def c := a.\ndef a := 1.\ndef a := 2.\ndef d := a.");
        assert_eq!(codes, [504]);
        assert_eq!(m.commands().len(), 4);
        assert_eq!(m[expr_id(&m, 1)].body(), &var_e(&m, 0, 9..10));
        let kir::CommandKind::LeftOut(left_out) = m.commands()[2].kind() else {
            panic!("the second definition left out");
        };
        let sir::Command::Definition(sir::Definition::Expression(def)) = left_out.as_ref() else {
            panic!("an expression definition");
        };
        assert_eq!(def.pattern.span(), Span::new(28, 29));
        assert_eq!(m[expr_id(&m, 2)].body(), &var_e(&m, 0, 45..46));
        // `a`, `c` and `d`
        assert_eq!(m.exprs().len(), 3);
        // whatever its kind
        let (m, codes) = forward("def a := 1.\ntype a := nat.\ntype T := a.");
        assert_eq!(codes, [504, 503]);
        assert_eq!(m.types().len(), 1);
        assert_eq!(m[type_id(&m, 0)].ty(), &kir::Type::error(span(37..38)));
        let text = shown(&forward_errors("def a := 1.\ndef a := 2."));
        assert!(text.contains("is already defined in this file"), "{text}");
    }

    #[test]
    fn a_help_of_no_definition_left_out() {
        let resolved = resolve_in(
            &mut Env::default(),
            SANDBOX,
            SourceId::File("test.snbx".into()),
            "#help x.\n#eval 1.",
        );
        assert_eq!(resolved.errors.len(), 1);
        let m = &resolved.value;
        assert_eq!(m.commands().len(), 2);
        let shown = kir::printer::In { value: m, names: m };
        assert_eq!(
            kir::printer::Printer::to_string(&kir::printer::Plain, &shown),
            "module test@0\n\n(* --- types --- *)\n\n(* --- expressions --- *)\ndef _@0.0 := 1\n\n(* --- commands --- *)\n(* left out *) help x\neval _@0.0"
        );
    }

    /// the errors of `src` resolved alone in forward
    fn forward_errors(src: &str) -> Vec<Error> {
        resolve_in(
            &mut Env::default(),
            CODE,
            SourceId::File("test.snbx".into()),
            src,
        )
        .errors
    }

    #[test]
    fn forward_shadows_a_previous_module() {
        let mut resolver = Env::default();
        let first = resolve_in(
            &mut resolver,
            SANDBOX,
            SourceId::File("test.snbx".into()),
            "def a := 1.\ndef b := 2.",
        )
        .value;
        let second = resolve_in(
            &mut resolver,
            CODE,
            SourceId::Url("input 1".into()),
            "def c := a.\ndef d := b.\ndef a := 3.",
        );
        assert!(second.is_ok());
        let m = &second.value;
        // `a` of this file, even before it; `b` of the previous module
        assert_eq!(m[expr_id(m, 1)].body(), &var_e(m, 0, 9..10));
        assert_eq!(m[expr_id(m, 2)].body(), &var(expr_id(&first, 1), 21..22));
    }

    #[test]
    fn resolve_forward_or_shadowed_over_the_same_scope() {
        let mut env = Env::default();
        let file = |src, kind| lowered(SourceId::File("test.snbx".into()), kind, src);
        env.keep(
            file("def a := 1.", SANDBOX)
                .resolve(&env)
                .into_result()
                .expect("no error"),
        );
        // `a` of the previous module, then a use before its definition
        assert!(file("#eval a.", SANDBOX).resolve(&env).is_ok());
        assert!(
            !file("def c := b.\ndef b := a.", SANDBOX)
                .resolve(&env)
                .is_ok()
        );
        let second = file("def c := b.\ndef b := a.", CODE)
            .resolve(&env)
            .into_result()
            .expect("no error");
        assert_eq!(second.id(), kir::ModuleId(1));
    }

    #[test]
    fn a_file_makes_a_module() {
        let source = SourceId::File(PathBuf::from("dir/answer.snbx"));
        let module = resolve_in(
            &mut Env::default(),
            SANDBOX,
            source,
            "(** m *)\n\ndef a := 42.",
        )
        .value;
        assert_eq!(module.name(), "answer");
        assert_eq!(module.doc(), &vec!["m".to_string()].into());
    }

    #[test]
    fn a_module_is_defined_even_with_errors() {
        let resolved = |src| {
            resolve_in(
                &mut Env::default(),
                SANDBOX,
                SourceId::File("test.snbx".into()),
                src,
            )
        };
        let failed = resolved("#eval x.");
        assert_eq!(failed.errors.len(), 1);
        assert!(failed.value.is_defined());
        assert_eq!(failed.value.commands().len(), 1);
        assert!(resolved("#eval 1.").value.is_defined());
    }

    #[test]
    fn previous_modules_put_their_last_definitions_in_scope() {
        let mut resolver = Env::default();
        let input = SourceId::Tui;
        let first = resolve_in(
            &mut resolver,
            SANDBOX,
            input(0),
            "def T := 1.\ntype T := nat.",
        );
        assert!(first.is_ok());
        // with errors: not defined, its names not in scope
        assert!(!resolve_in(&mut resolver, SANDBOX, input(1), "def c := x.").is_ok());
        let codes = |n, src| {
            let resolved = resolve_in(&mut resolver.clone(), SANDBOX, input(n), src);
            let codes: Vec<_> = (&resolved.errors).into_iter().map(|e| e.code()).collect();
            codes
        };
        // `T` is a type now, `c` was never defined
        assert_eq!(codes(2, "#eval T."), [503]);
        assert_eq!(codes(3, "#eval c."), [501]);
        assert!(codes(4, "def x : T := 1.").is_empty());
    }

    #[test]
    fn the_project_grows_with_each_file() {
        let mut resolver = Env::default();
        let file = SourceId::File(PathBuf::from("first.snbx"));
        let first = resolve_in(&mut resolver, SANDBOX, file, "def a := 1.");
        // inputs of the TUI: a module each, importing the previous ones
        let input = SourceId::Tui;
        let second = resolve_in(&mut resolver, SANDBOX, input(1), "def b := a.");
        let third = resolve_in(&mut resolver, SANDBOX, input(2), "def b := 2.\n#eval b.");

        assert!(first.is_ok() && second.is_ok() && third.is_ok());
        // a module per input
        assert_ne!(second.value.id(), third.value.id());
        // each file makes a module: `b` is the first definition of the second
        let (a, b) = (expr_id(&first.value, 0), expr_id(&second.value, 0));
        assert_eq!((a.to_string(), b.to_string()), ("0.0".into(), "1.0".into()));
        assert_eq!(second.value.name_of(b), "b");
        assert_eq!(second.value[b].body(), &var(a, 9..10));
        // a redefinition in a later input: the earlier id stays valid
        let b2 = expr_id(&third.value, 0);
        assert_eq!(b2.to_string(), "2.0");
        assert_eq!(third.value.name_of(b2), "b");
        assert_eq!(evaluated(&third.value, 1), Some(&var(b2, 18..19)));
    }
}
