//! `sir` → `kir`, for every file of a project (files, TUI inputs), the first
//! pass between them: each file makes a module; every expression and type
//! definition gets an id (`ExprId`, `TypeId`: its module and its index in
//! it), and every use is resolved to the definition it refers to: the last
//! one with that name, before it, in this module or a previous one.

mod builder;
mod error;
pub use builder::Builder;

use error::Expected;

use crate::{Checked, CheckedResult, Partial, Pass};
use errors::{Errors, Message, ResultErrors as _};
use ir::kir::{DocumentedStore as _, ExprStore as _, ModuleStore as _, TypeStore as _};
use ir::location::{SourceId, Spanned};
use ir::{kir, sir};
use pp::{Pretty as _, Theme};
use std::collections::HashMap;
use std::path::Path;

type Result<T> = std::result::Result<T, Errors>;

// ============================================================================
// Definition Identifiers
// ============================================================================

/// a definition of either kind, for the one namespace of the names: what a
/// name refers to before its kind is checked
#[deprecated(note = "use `kir::ExprId` or `kir::TypeId`, the id of its kind")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DefId {
    Type(kir::TypeId),
    Expr(kir::ExprId),
}

#[allow(deprecated)]
impl From<kir::ExprId> for DefId {
    fn from(id: kir::ExprId) -> Self {
        DefId::Expr(id)
    }
}

#[allow(deprecated)]
impl From<kir::TypeId> for DefId {
    fn from(id: kir::TypeId) -> Self {
        DefId::Type(id)
    }
}

// ============================================================================
// Resolver
// ============================================================================

/// resolves the files of a project; it grows with each file: the modules
/// and the names visible after it (a module imports the previous ones)
#[allow(deprecated)] // `DefId`, see `scope`
#[derive(Debug, Default, Clone)]
pub struct Resolver {
    /// every module resolved
    program: kir::Program,
    /// the definition each name refers to at this point, of any kind (one
    /// namespace): the last one
    scope: HashMap<String, DefId>,
    /// print the `kir`
    debug: bool,
}

#[allow(deprecated)] // `DefId`, see `scope`
impl Resolver {
    /// every module resolved
    pub fn program(&self) -> &kir::Program {
        &self.program
    }
}

#[allow(deprecated)] // `DefId`, see `scope`
impl Pass for Resolver {
    type Builder = Builder;
    type Input = Checked<sir::File>;
    type Output = kir::Module;

    /// resolve every command of `file`, in a new module importing the
    /// previous ones; a command with an unknown name is left out, with its
    /// errors
    // both variants hold the whole module: boxing the error saves nothing
    #[allow(clippy::result_large_err)]
    fn run(&mut self, file: &Checked<sir::File>) -> CheckedResult<kir::Module> {
        let id = self.program.declare_module(module_name(&file.source));
        if let Some(doc) = &file.module_doc {
            self.program.set_doc_of(id, doc.clone());
        }
        let commands: Partial<()> = file
            .commands
            .iter()
            .map(|cmd| match self.command(id, cmd) {
                Ok(()) => Partial::ok(()),
                Err(errs) => {
                    let recovery = recovery(&cmd.kind);
                    Partial::ok(()).with_errors(
                        errs.into_iter()
                            .map(|err| err.with_recovery(Message::text(recovery))),
                    )
                }
            })
            .collect();
        self.program.define_module(id);
        let module = self.program.module(id);
        if self.debug && commands.errors.is_empty() {
            let shown = kir::In {
                value: module,
                program: &self.program,
            };
            println!("{}", shown.make_string(&Theme::colored()));
        }
        Partial {
            value: module.clone(),
            errors: commands.errors,
        }
        .check()
    }
}

#[allow(deprecated)] // `DefId`, see `scope`
impl Resolver {
    /// the definition `var` refers to, of any kind; `expected` for the error
    fn resolve(&self, var: &sir::Node<String>, expected: Expected) -> Result<kir::Node<DefId>> {
        let id = *self
            .scope
            .get(&var.value)
            .ok_or_else(|| error::variable_not_found(&var.value, expected, var.span()))?;
        Ok(kir::Node {
            value: id,
            span: var.span(),
        })
    }

    /// the expression definition `var` refers to
    fn resolve_expr(&self, var: &sir::Node<String>) -> Result<kir::Node<kir::ExprId>> {
        let found = self.resolve(var, Expected::Expression)?;
        match found.value {
            DefId::Expr(id) => Ok(kir::Node {
                value: id,
                span: found.span,
            }),
            DefId::Type(_) => Err(error::type_used_as_expression(&var.value, var.span()).into()),
        }
    }

    /// the type definition `var` refers to
    fn resolve_type(&self, var: &sir::Node<String>) -> Result<kir::Node<kir::TypeId>> {
        let found = self.resolve(var, Expected::Type)?;
        match found.value {
            DefId::Type(id) => Ok(kir::Node {
                value: id,
                span: found.span,
            }),
            DefId::Expr(_) => Err(error::expression_used_as_type(&var.value, var.span()).into()),
        }
    }

    /// resolve one command, added to the module `id`, being built
    fn command(&mut self, id: kir::ModuleId, cmd: &sir::Command) -> Result<()> {
        let command = match &cmd.kind {
            sir::CommandKind::ExpressionDefinition(def) => {
                return self.expression_definition(id, def).map(|_| ());
            }
            sir::CommandKind::TypeDefinition(def) => {
                return self.type_definition(id, def).map(|_| ());
            }
            sir::CommandKind::Eval(expr) => kir::Command::eval(self.expression(expr)?),
            sir::CommandKind::TypeOf(expr) => kir::Command::type_of(self.expression(expr)?),
            sir::CommandKind::Help(var) => {
                let found = self.resolve(var, Expected::Any)?;
                let span = found.span;
                let scope = &self.program;
                match found.value {
                    DefId::Type(value) => kir::Command::help_type(scope, kir::Node { value, span }),
                    DefId::Expr(value) => kir::Command::help_expr(scope, kir::Node { value, span }),
                }
            }
        };
        self.program.building(id).command(command);
        Ok(())
    }

    /// the name is defined even when the body has an error (without body):
    /// its uses after it are not reported again
    fn expression_definition(
        &mut self,
        module: kir::ModuleId,
        def: &sir::ExpressionDefinition,
    ) -> Result<kir::ExprId> {
        let resolved = self
            .expression(&def.body)
            .combine(def.ty.as_ref().map(|ty| self.ty(ty)).transpose());
        let module = self.program.building(module);
        let sir::Pattern::Variable(name) = &def.pattern;
        let id = module.declare_expr(name.clone(), def.span());
        module.command(kir::Command::define_expr(&*module, id));
        if let Some(doc) = &def.doc {
            module.set_doc_of(id, doc.clone());
        }
        let resolved = match resolved {
            Ok((body, ty)) => {
                if let Some(ty) = ty {
                    module.type_expr(id, ty);
                }
                module.define_expr(id, body);
                Ok(())
            }
            Err(errs) => {
                module.leave_out_expr(id);
                Err(errs)
            }
        };
        self.scope.insert(name.value.clone(), id.into());
        resolved.map(|()| id)
    }

    /// as `expression_definition`, for a type
    fn type_definition(
        &mut self,
        module: kir::ModuleId,
        def: &sir::TypeDefinition,
    ) -> Result<kir::TypeId> {
        let resolved = self.ty(&def.ty);
        let module = self.program.building(module);
        let id = module.declare_type(def.name.clone(), def.span());
        module.command(kir::Command::define_type(&*module, id));
        if let Some(doc) = &def.doc {
            module.set_doc_of(id, doc.clone());
        }
        let resolved = match resolved {
            Ok(ty) => {
                module.define_type(id, ty);
                Ok(())
            }
            Err(errs) => {
                module.leave_out_type(id);
                Err(errs)
            }
        };
        self.scope.insert(def.name.value.clone(), id.into());
        resolved.map(|()| id)
    }

    fn ty(&self, ty: &sir::Type) -> Result<kir::Type> {
        Ok(match ty {
            sir::Type::Builtin(b) => kir::Type::builtin(b.clone()),
            sir::Type::Variable(var) => kir::Type::variable(&self.program, self.resolve_type(var)?),
        })
    }

    fn expression(&self, expr: &sir::Expression) -> Result<kir::Expression> {
        Ok(match &expr.kind {
            sir::ExpressionKind::Variable(var) => {
                kir::Expression::variable(&self.program, self.resolve_expr(var)?)
            }
            sir::ExpressionKind::Constant(c) => kir::Expression::constant(match c {
                sir::Constant::Bool(b) => kir::Constant::Bool(b.clone()),
                sir::Constant::Number(n) => kir::Constant::Number(n.clone()),
                sir::Constant::Character(c) => kir::Constant::Character(c.clone()),
            }),
            sir::ExpressionKind::Typed { expr, ty } => {
                let (expr, ty) = self.expression(expr).combine(self.ty(ty))?;
                kir::Expression::typed(expr, ty)
            }
        })
    }
}

/// what is done with `kind` when it has an error: a definition keeps its
/// name, without body, so its uses are not reported again
fn recovery(kind: &sir::CommandKind) -> &'static str {
    match kind {
        sir::CommandKind::ExpressionDefinition(_) | sir::CommandKind::TypeDefinition(_) => {
            "the definition is left out, its uses are not checked"
        }
        sir::CommandKind::Eval(_) | sir::CommandKind::TypeOf(_) | sir::CommandKind::Help(_) => {
            "the command is left out"
        }
    }
}

/// the name of the module a source makes: a file or a URL (LSP) named after
/// its stem (`file:///dir/main.st` is `main`), an input of the TUI after its
/// name (`input 3` is `input_3`); `unknown` without a name (`..`)
fn module_name(source: &SourceId) -> String {
    let stem = |path: &Path| {
        path.file_stem().map_or_else(
            || "unknown".to_string(),
            |stem| stem.to_string_lossy().into_owned(),
        )
    };
    match source {
        SourceId::File(path) => stem(path),
        SourceId::Url(url) => stem(Path::new(url)).replace(' ', "_"),
        SourceId::Repl => "repl".to_string(),
        SourceId::Unknown => "unknown".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Builder as _;
    use crate::lexer::Lexer;
    use crate::lowerer::Lowerer;
    use crate::parser::Parser;
    use ir::kir::{Documented as _, Named as _, NamedStore as _};
    use ir::location::Span;
    use std::ops::Range;
    use std::path::PathBuf;

    /// lex, parse, lower and resolve `src`, a file of `source`, with
    /// `resolver`
    fn resolve_in(resolver: &mut Resolver, source: SourceId, src: &str) -> Partial<kir::Module> {
        let tokens = Lexer::builder()
            .build()
            .run(src)
            .unwrap_or_else(|_| panic!("lexing error in {src}"));
        let pir = Parser::builder()
            .source(source)
            .build()
            .run(&tokens)
            .unwrap_or_else(|_| panic!("parsing error in {src}"));
        let sir = Lowerer::default()
            .run(&pir)
            .unwrap_or_else(|_| panic!("lowering error in {src}"));
        resolver.run(&sir).into()
    }

    /// `src` resolved alone, without error
    fn resolve(src: &str) -> kir::Module {
        let resolved = resolve_in(&mut Resolver::default(), SourceId::Repl, src);
        assert!(
            resolved.is_ok(),
            "{} errors in {src}",
            resolved.errors.len()
        );
        resolved.value
    }

    /// the errors of `src` resolved alone
    fn errors(src: &str) -> Errors {
        resolve_in(&mut Resolver::default(), SourceId::Repl, src).errors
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
        let module = resolve("(** the answer *)\nDef a := 42.\n(* not a doc *)\nType T := nat.");
        let a = &module[expr_id(&module, 0)];
        assert_eq!((a.name(), a.name_span()), ("a", span(22..23)));
        assert_eq!(a.span(), span(22..29));
        assert_eq!(a.doc(), &vec!["the answer".to_string()].into());
        assert!(module[type_id(&module, 0)].doc().is_empty());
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
        let resolved = resolve_in(
            &mut Resolver::default(),
            SourceId::Repl,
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
    fn a_file_makes_a_module() {
        let mut resolver = Resolver::default();
        let source = SourceId::File(PathBuf::from("dir/answer.st"));
        let kir = resolve_in(&mut resolver, source, "(** m *)\n\nDef a := 42.").value;
        let module = resolver.program().module(kir.id());
        assert_eq!(module.name(), "answer");
        assert_eq!(module.parent(), kir::module::Parent::Program);
        assert_eq!(module.doc(), &vec!["m".to_string()].into());
        assert_eq!(resolver.program().path(kir.id()), "answer");
    }

    #[test]
    fn names_of_the_modules() {
        let cases = [
            (SourceId::Url("input 3".into()), "input_3"),
            // a document of the LSP: its stem, not the whole URL
            (
                SourceId::Url("file:///home/me/project/main.st".into()),
                "main",
            ),
            (SourceId::Repl, "repl"),
            (SourceId::Unknown, "unknown"),
            // a path without a file name
            (SourceId::File(PathBuf::from("..")), "unknown"),
            (SourceId::File(PathBuf::from("/")), "unknown"),
        ];
        for (source, name) in cases {
            assert_eq!(module_name(&source), name, "{source:?}");
        }
    }

    #[test]
    fn the_project_grows_with_each_file() {
        let mut resolver = Resolver::builder().build();
        let file = SourceId::File(PathBuf::from("first.st"));
        let first = resolve_in(&mut resolver, file, "Def a := 1.");
        // inputs of the TUI: a module each, importing the previous ones
        let input = |n: usize| SourceId::Url(format!("input {n}"));
        let second = resolve_in(&mut resolver, input(1), "Def b := a.");
        let third = resolve_in(&mut resolver, input(2), "Def b := 2.\nEval b.");

        assert!(first.is_ok() && second.is_ok() && third.is_ok());
        // a module per input
        assert_ne!(second.value.id(), third.value.id());
        // each file makes a module: `b` is the first definition of the second
        let (a, b) = (expr_id(&first.value, 0), expr_id(&second.value, 0));
        assert_eq!((a.to_string(), b.to_string()), ("0.0".into(), "1.0".into()));
        assert_eq!(resolver.program().name_of(b), "b");
        assert_eq!(second.value[b].body(), Some(&var(a, 9..10)));
        // a redefinition in a later input: the earlier id stays valid
        let b2 = expr_id(&third.value, 0);
        assert_eq!(b2.to_string(), "2.0");
        assert_eq!(resolver.program().name_of(b2), "b");
        assert_eq!(resolver.program().name_of(b), "b");
        assert_eq!(
            third.value.commands()[1].kind(),
            &kir::CommandKind::Eval(var(b2, 17..18))
        );
    }
}
