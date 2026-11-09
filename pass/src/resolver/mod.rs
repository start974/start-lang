//! `sir` → `kir`, for every file of a project (files, TUI inputs), the first
//! pass between them: each file makes a module; every expression and type
//! definition gets an id (`ExprId`, `TypeId`: its module and its index in
//! it), and every use is resolved to the definition it refers to, by the
//! mode of the resolver, its type: in `Ordered`, the last one with that name before
//! it, in this module or a previous one; in `Forward`, the one of the file,
//! wherever it is, or else the last one of a previous module.

mod builder;
mod error;
mod forward;
mod ordered;
mod resolving;
mod scope;
pub use builder::Builder;
pub use forward::Forward;
pub use ordered::Ordered;
pub use resolving::Resolver;

use scope::Scope;

use crate::checked::check;
use crate::{Checked, CheckedResult, Pass};
use errors::Errors;

use ir::{kir, sir};
use pp::{Pretty as _, Theme};

type Result<T> = std::result::Result<T, Errors>;

// ============================================================================
// Modes
// ============================================================================

/// the first step on a file, by its mode: what a mode must define to
/// declare a module, an expression, a type
pub trait Declare: Default {
    /// declare the module of `file` in `program`, and what the mode declares
    /// before the commands; the names it puts in scope now go in `scope`
    fn declare_module(
        &mut self,
        program: &mut kir::Program,
        scope: &mut Scope,
        file: &sir::File,
    ) -> kir::ModuleId;

    /// the id of the expression definition `def`, or an error if it cannot
    /// be defined (its name is defined twice): it is then not resolved
    fn declare_expr(
        &mut self,
        module: &mut kir::Module,
        def: &sir::ExpressionDefinition,
    ) -> Result<kir::ExprId>;

    /// as `declare_expr`, for a type
    fn declare_type(
        &mut self,
        module: &mut kir::Module,
        def: &sir::TypeDefinition,
    ) -> Result<kir::TypeId>;
}

/// the second step on a file, by its mode: what a mode must define once a
/// definition is resolved
pub trait Resolve {
    /// the expression definition `id`, named `name`, is defined: what the
    /// names in `scope` become
    fn defined_expr(scope: &mut Scope, name: &str, id: kir::ExprId);

    /// as `defined_expr`, for a type
    fn defined_type(scope: &mut Scope, name: &str, id: kir::TypeId);
}

// ============================================================================
// Pass
// ============================================================================

// a mode is a type without data: `'static`, as `Pass::Output` asks
impl<M> Pass for Resolver<M>
where
    M: Declare + Resolve + 'static,
{
    type Builder = Builder<M>;
    type Input<'i> = Checked<sir::File>;
    /// the program, and its new module
    type Output<'o> = (kir::Program, kir::ModuleId);

    /// resolve every command of `file`, in a new module importing the
    /// previous ones, in two steps: each definition declared (`Declare`),
    /// then each body and command resolved (`Resolve`); in `Ordered`, both
    /// steps one command after the other, in `Forward`, every declaration
    /// first; a command with an unknown name is left out, with its errors,
    /// and the module is then not defined
    // both variants hold the whole module: boxing the error saves nothing
    #[allow(clippy::result_large_err)]
    fn run(&mut self, file: &Checked<sir::File>) -> CheckedResult<(kir::Program, kir::ModuleId)> {
        let id = self.module(file)?;
        if self.debug {
            let shown = kir::In {
                value: self.program.module(id),
                program: &self.program,
            };
            println!("{}", shown.make_string(&Theme::colored()));
        }
        // the resolver is done: it keeps nothing
        check(Ok((std::mem::take(self).program, id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Builder as _;
    use crate::lexer::Lexing as _;
    use crate::lowerer::Lowerer;
    use crate::parser::Parser;
    use ir::kir::{Documented as _, ModuleStore as _, Named as _, NamedStore as _};
    use ir::location::{SourceId, Span, Spanned as _};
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

    /// lex, parse, lower and resolve `src`, a file of `source`, in the mode
    /// `M`, after the modules of `program`; `program` gets the new module,
    /// even with errors
    fn resolve_in<M>(program: &mut kir::Program, source: SourceId, src: &str) -> Resolved
    where
        M: Declare + Resolve + 'static,
    {
        let tokens = src
            .lex(source.clone())
            .unwrap_or_else(|_| panic!("lexing error in {src}"));
        let pir = Parser::builder()
            .source(source)
            .build()
            .run(&tokens)
            .unwrap_or_else(|_| panic!("parsing error in {src}"));
        let sir = Lowerer::builder()
            .build()
            .run(&pir)
            .unwrap_or_else(|_| panic!("lowering error in {src}"));
        let mut resolver = Resolver::<M>::builder()
            .program(std::mem::take(program))
            .build();
        // the module, even with errors: `run` gives back only the errors then
        let errors = resolver.module(&sir).err().unwrap_or_default();
        *program = resolver.program;
        // a copy: the tests keep it after resolving another file
        let value = program.modules().last().expect("the new module").clone();
        Resolved { value, errors }
    }

    /// `src` resolved alone, without error
    fn resolve(src: &str) -> kir::Module {
        let resolved = resolve_in::<Ordered>(
            &mut kir::Program::default(),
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

    /// `src` resolved alone in `Forward`: the module, and its error codes
    fn forward(src: &str) -> (kir::Module, Vec<i32>) {
        let mut program = kir::Program::default();
        let resolved = resolve_in::<Forward>(&mut program, SourceId::File("test.snbx".into()), src);
        let codes = (&resolved.errors)
            .into_iter()
            .map(|err| err.code())
            .collect();
        (resolved.value, codes)
    }

    /// the errors of `src` resolved alone
    fn errors(src: &str) -> Errors {
        resolve_in::<Ordered>(
            &mut kir::Program::default(),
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

    /// a use of the type definition `item` of `module`, at `range`
    fn var_t(module: &kir::Module, item: usize, range: Range<usize>) -> kir::Type {
        kir::Type::variable(&Any, reference(type_id(module, item), range))
    }

    #[test]
    fn uses_resolved_to_their_definition() {
        type Expected = fn(&kir::Module) -> kir::CommandKind;
        let cases: [(&str, Expected); 4] = [
            ("Def x := 1.\nEval x.", |m| {
                kir::CommandKind::Eval(var_e(m, 0, 17..18))
            }),
            ("Type T := nat.\nDef x := 1.\nEval x : T.", |m| {
                kir::CommandKind::Eval(kir::Expression::typed(
                    var_e(m, 0, 32..33),
                    var_t(m, 0, 36..37),
                ))
            }),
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
        assert_eq!(
            module.commands()[2].kind(),
            &kir::CommandKind::Eval(var_e(m, 1, 29..30))
        );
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
        // `a` is no type: the error is given, `b` is defined without its type
        let resolved = resolve_in::<Ordered>(
            &mut kir::Program::default(),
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
        assert_eq!(b.ty(), None);
    }

    #[test]
    fn recovery_of_a_definition_or_a_command() {
        let cases = [
            (
                "Def a := x.",
                "the definition is left out, its uses are not checked",
            ),
            (
                "Type T := U.",
                "the definition is left out, its uses are not checked",
            ),
            ("Eval x.", "the command is left out"),
        ];
        for (src, recovery) in cases {
            let text = format!("{:?}", errors(src));
            assert!(text.contains(recovery), "{src}: {text}");
        }
    }

    #[test]
    fn command_with_an_error_left_out_without_cascade() {
        let resolved = resolve_in::<Ordered>(
            &mut kir::Program::default(),
            SourceId::File("test.snbx".into()),
            "Def a := x.\nType T := U.\nEval a.\nEval 1 : T.",
        );
        assert_eq!(resolved.errors.len(), 2);
        // the broken definitions keep their id and their place, without body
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
        assert_eq!(m[expr_id(m, 0)].body(), None);
        assert_eq!(m[type_id(m, 0)].ty(), None);
    }

    #[test]
    fn ordered_help_shows_the_definition_in_force() {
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
        assert_eq!(
            m.commands()[0].kind(),
            &kir::CommandKind::Eval(var_e(&m, 0, 5..6))
        );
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
        // every use refers to the first; the second is not resolved nor
        // placed: it stays declared, without body
        let (m, codes) = forward("Eval a.\nDef a := 1.\nDef a := 2.\nEval a.");
        assert_eq!(codes, [304]);
        assert_eq!(m.commands().len(), 3);
        assert_eq!(
            m.commands()[0].kind(),
            &kir::CommandKind::Eval(var_e(&m, 0, 5..6))
        );
        assert_eq!(
            m.commands()[2].kind(),
            &kir::CommandKind::Eval(var_e(&m, 0, 37..38))
        );
        assert_eq!(m[expr_id(&m, 1)].body(), None);
        // whatever its kind
        let (m, codes) = forward("Def a := 1.\nType a := nat.\nType T := a.");
        assert_eq!(codes, [304, 303]);
        assert_eq!(m[type_id(&m, 0)].ty(), None);
        let text = format!("{:?}", forward_errors("Def a := 1.\nDef a := 2."));
        assert!(text.contains("is already defined in this file"), "{text}");
    }

    /// the errors of `src` resolved alone in `Forward`
    fn forward_errors(src: &str) -> Errors {
        let mut program = kir::Program::default();
        resolve_in::<Forward>(&mut program, SourceId::File("test.snbx".into()), src).errors
    }

    #[test]
    fn forward_shadows_a_previous_module() {
        let mut program = kir::Program::default();
        let first = resolve_in::<Ordered>(
            &mut program,
            SourceId::File("test.snbx".into()),
            "Def a := 1.\nDef b := 2.",
        )
        .value;
        let second = resolve_in::<Forward>(
            &mut program,
            SourceId::Url("input 1".into()),
            "Eval a.\nEval b.\nDef a := 3.",
        );
        assert!(second.is_ok());
        let m = &second.value;
        // `a` of this file, even before it; `b` of the previous module
        assert_eq!(
            m.commands()[0].kind(),
            &kir::CommandKind::Eval(var_e(m, 0, 5..6))
        );
        assert_eq!(
            m.commands()[1].kind(),
            &kir::CommandKind::Eval(var(expr_id(&first, 1), 13..14))
        );
    }

    #[test]
    fn a_file_makes_a_module() {
        let mut program = kir::Program::default();
        let source = SourceId::File(PathBuf::from("dir/answer.st"));
        let kir = resolve_in::<Ordered>(&mut program, source, "(** m *)\n\nDef a := 42.").value;
        let module = program.module(kir.id());
        assert_eq!(module.name(), "answer");
        assert_eq!(module.parent(), kir::module::Parent::Program);
        assert_eq!(module.doc(), &vec!["m".to_string()].into());
        assert_eq!(program.path(kir.id()), "answer");
    }

    #[test]
    fn a_module_is_defined_only_without_error() {
        let mut program = kir::Program::default();
        assert!(
            resolve_in::<Ordered>(&mut program, SourceId::File("test.snbx".into()), "Eval x.")
                .errors
                .len()
                == 1
        );
        // still being built: `building` panics on a defined module
        let id = program.modules()[0].id();
        program.building(id);
    }

    #[test]
    #[should_panic(expected = "a module built until it is defined")]
    fn a_module_without_error_is_defined() {
        let mut program = kir::Program::default();
        assert!(
            resolve_in::<Ordered>(&mut program, SourceId::File("test.snbx".into()), "Eval 1.")
                .is_ok()
        );
        let id = program.modules()[0].id();
        program.building(id);
    }

    #[test]
    fn a_program_given_puts_its_last_definitions_in_scope() {
        let mut program = kir::Program::default();
        let input = SourceId::Tui;
        let first = resolve_in::<Ordered>(&mut program, input(0), "Def T := 1.\nType T := nat.");
        assert!(first.is_ok());
        // with errors: not defined, its names not in scope
        assert!(!resolve_in::<Ordered>(&mut program, input(1), "Def c := x.").is_ok());
        let codes = |n, src| {
            let resolved = resolve_in::<Ordered>(&mut program.clone(), input(n), src);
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
        let mut program = kir::Program::default();
        let file = SourceId::File(PathBuf::from("first.st"));
        let first = resolve_in::<Ordered>(&mut program, file, "Def a := 1.");
        // inputs of the TUI: a module each, importing the previous ones
        let input = SourceId::Tui;
        let second = resolve_in::<Ordered>(&mut program, input(1), "Def b := a.");
        let third = resolve_in::<Ordered>(&mut program, input(2), "Def b := 2.\nEval b.");

        assert!(first.is_ok() && second.is_ok() && third.is_ok());
        // a module per input
        assert_ne!(second.value.id(), third.value.id());
        // each file makes a module: `b` is the first definition of the second
        let (a, b) = (expr_id(&first.value, 0), expr_id(&second.value, 0));
        assert_eq!((a.to_string(), b.to_string()), ("0.0".into(), "1.0".into()));
        assert_eq!(program.name_of(b), "b");
        assert_eq!(second.value[b].body(), Some(&var(a, 9..10)));
        // a redefinition in a later input: the earlier id stays valid
        let b2 = expr_id(&third.value, 0);
        assert_eq!(b2.to_string(), "2.0");
        assert_eq!(program.name_of(b2), "b");
        assert_eq!(program.name_of(b), "b");
        assert_eq!(
            third.value.commands()[1].kind(),
            &kir::CommandKind::Eval(var(b2, 17..18))
        );
    }
}
