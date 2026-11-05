//! `sir` → `kir`, for every file of a project (files, TUI inputs), the first
//! pass between them: each file makes a module; every expression and type
//! definition gets an id (`ExprId`, `TypeId`: its module and its index in
//! it), and every use is resolved to the definition it refers to: the last
//! one with that name, before it, in this module or a previous one.

mod error;

use error::Expected;

use crate::{Checked, CheckedResult, Partial};
use errors::{Errors, Message, ResultErrors as _};
use ir::location::{SourceId, Spanned};
use ir::{kir, sir};
use std::collections::HashMap;

type Result<T> = std::result::Result<T, Errors>;

// ============================================================================
// Resolver
// ============================================================================

/// a module and its definitions, by kind
#[derive(Debug, Clone)]
struct Module {
    info: kir::ModuleInfo,
    /// indexed by the `item` of an `ExprId`
    exprs: Vec<kir::DefInfo>,
    /// indexed by the `item` of a `TypeId`
    types: Vec<kir::DefInfo>,
}

/// resolves the files of a project; it grows with each file: the modules
/// and the names visible after it (a module imports the previous ones)
#[derive(Debug, Default, Clone)]
pub struct Resolver {
    /// every module, indexed by `ModuleId`; the last one is being resolved
    modules: Vec<Module>,
    /// the definition each name refers to at this point, of any kind (one
    /// namespace): the last one
    scope: HashMap<String, kir::DefRef>,
    /// print the `kir`
    pub(crate) debug: bool,
}

/// arguments of a `Resolver`
#[derive(Debug, Default, Clone, Copy)]
pub struct ResolverBuilder {
    debug: bool,
}

impl ResolverBuilder {
    /// print the `kir`
    pub fn debug(mut self, debug: bool) -> Self {
        self.debug = debug;
        self
    }

    pub fn build(self) -> Resolver {
        Resolver {
            debug: self.debug,
            ..Resolver::default()
        }
    }
}

impl Resolver {
    pub fn builder() -> ResolverBuilder {
        ResolverBuilder::default()
    }

    /// the definition `id`
    pub fn def(&self, id: kir::DefRef) -> &kir::DefInfo {
        match id {
            kir::DefRef::Expr(id) => &self.modules[id.module.0 as usize].exprs[id.item as usize],
            kir::DefRef::Type(id) => &self.modules[id.module.0 as usize].types[id.item as usize],
        }
    }

    /// the module `id`
    pub fn module(&self, id: kir::ModuleId) -> &kir::ModuleInfo {
        &self.modules[id.0 as usize].info
    }

    /// the names of the modules from the root to `id`, separated by `.`
    pub fn path(&self, id: kir::ModuleId) -> String {
        let info = self.module(id);
        match info.parent {
            Some(parent) => format!("{}.{}", self.path(parent), info.name),
            None => info.name.clone(),
        }
    }

    /// resolve every command of `file`, in a new module importing the
    /// previous ones; a command with an unknown name is left out, with its
    /// errors
    pub fn run(&mut self, file: &Checked<sir::File>) -> CheckedResult<kir::Module> {
        let module = kir::ModuleId(self.modules.len() as u32);
        self.modules.push(Module {
            info: kir::ModuleInfo {
                parent: None,
                name: module_name(&file.source),
                doc: file.module_doc.clone(),
            },
            exprs: Vec::new(),
            types: Vec::new(),
        });
        let commands: Partial<Vec<_>> = file
            .commands
            .iter()
            .map(|cmd| match self.command(cmd) {
                Ok(cmd) => Partial::ok(Some(cmd)),
                Err(errs) => Partial::ok(None).with_errors(
                    errs.into_iter()
                        .map(|err| err.with_recovery(Message::text("the command is left out"))),
                ),
            })
            .collect();
        // the definitions made by this file: its module
        let current = &self.modules[module.0 as usize];
        let exprs = (current.exprs.iter().enumerate()).map(|(item, info)| {
            let id = kir::ExprId {
                module,
                item: item as u32,
            };
            (id.into(), info.clone())
        });
        let types = (current.types.iter().enumerate()).map(|(item, info)| {
            let id = kir::TypeId {
                module,
                item: item as u32,
            };
            (id.into(), info.clone())
        });
        let defs = exprs.chain(types).collect();
        commands
            .map(|commands| kir::Module {
                id: module,
                commands: commands.into_iter().flatten().collect(),
                defs,
            })
            .check_debug(self.debug)
    }

    /// the module being resolved, and its id
    fn current(&mut self) -> (kir::ModuleId, &mut Module) {
        let module = kir::ModuleId(self.modules.len() as u32 - 1);
        (
            module,
            self.modules.last_mut().expect("`run` makes a module"),
        )
    }

    /// a new expression definition of the current module, visible after it
    fn define_expr(&mut self, info: kir::DefInfo) -> kir::ExprId {
        let name = info.name.value.clone();
        let (module, current) = self.current();
        let id = kir::ExprId {
            module,
            item: current.exprs.len() as u32,
        };
        current.exprs.push(info);
        self.scope.insert(name, id.into());
        id
    }

    /// a new type definition of the current module, visible after it
    fn define_type(&mut self, info: kir::DefInfo) -> kir::TypeId {
        let name = info.name.value.clone();
        let (module, current) = self.current();
        let id = kir::TypeId {
            module,
            item: current.types.len() as u32,
        };
        current.types.push(info);
        self.scope.insert(name, id.into());
        id
    }

    /// the definition `var` refers to, of any kind; `expected` for the error
    fn resolve(
        &self,
        var: &sir::Node<String>,
        expected: Expected,
    ) -> Result<kir::Node<kir::Identifier<kir::DefRef>>> {
        let id = *self
            .scope
            .get(&var.value)
            .ok_or_else(|| error::variable_not_found(&var.value, expected, var.span()))?;
        Ok(kir::Node {
            value: kir::Identifier {
                name: var.value.clone(),
                id,
            },
            span: var.span(),
        })
    }

    /// the expression definition `var` refers to
    fn resolve_expr(
        &self,
        var: &sir::Node<String>,
    ) -> Result<kir::Node<kir::Identifier<kir::ExprId>>> {
        let found = self.resolve(var, Expected::Expression)?;
        match found.value.id {
            kir::DefRef::Expr(id) => Ok(kir::Node {
                value: kir::Identifier {
                    name: found.value.name,
                    id,
                },
                span: found.span,
            }),
            kir::DefRef::Type(_) => {
                Err(error::type_used_as_expression(&var.value, var.span()).into())
            }
        }
    }

    /// the type definition `var` refers to
    fn resolve_type(
        &self,
        var: &sir::Node<String>,
    ) -> Result<kir::Node<kir::Identifier<kir::TypeId>>> {
        let found = self.resolve(var, Expected::Type)?;
        match found.value.id {
            kir::DefRef::Type(id) => Ok(kir::Node {
                value: kir::Identifier {
                    name: found.value.name,
                    id,
                },
                span: found.span,
            }),
            kir::DefRef::Expr(_) => {
                Err(error::expression_used_as_type(&var.value, var.span()).into())
            }
        }
    }

    /// resolve one command
    fn command(&mut self, cmd: &sir::Command) -> Result<kir::Command> {
        let kind = match &cmd.kind {
            sir::CommandKind::ExpressionDefinition(def) => {
                kir::CommandKind::ExpressionDefinition(Box::new(self.expression_definition(def)?))
            }
            sir::CommandKind::TypeDefinition(def) => {
                kir::CommandKind::TypeDefinition(self.type_definition(def)?)
            }
            sir::CommandKind::Eval(expr) => kir::CommandKind::Eval(self.expression(expr)?),
            sir::CommandKind::TypeOf(expr) => kir::CommandKind::TypeOf(self.expression(expr)?),
            sir::CommandKind::Help(var) => {
                kir::CommandKind::Help(self.resolve(var, Expected::Any)?)
            }
        };
        Ok(kir::Command {
            kind,
            span: cmd.span,
        })
    }

    /// the name is defined even when the body has an error: its uses after it
    /// are not reported again
    fn expression_definition(
        &mut self,
        def: &sir::ExpressionDefinition,
    ) -> Result<kir::ExpressionDefinition> {
        let body = self
            .expression(&def.body)
            .combine(def.ty.as_ref().map(|ty| self.ty(ty)).transpose());
        let sir::Pattern::Variable(name) = &def.pattern;
        let id = self.define_expr(kir::DefInfo {
            name: name.clone(),
            span: def.span(),
            doc: def.doc.clone(),
        });
        let (body, ty) = body?;
        Ok(kir::ExpressionDefinition {
            pattern: kir::Pattern::Variable(kir::Node {
                value: kir::Identifier {
                    name: name.value.clone(),
                    id,
                },
                span: name.span,
            }),
            ty,
            body,
        })
    }

    fn type_definition(&mut self, def: &sir::TypeDefinition) -> Result<kir::TypeDefinition> {
        let ty = self.ty(&def.ty);
        let id = self.define_type(kir::DefInfo {
            name: def.name.clone(),
            span: def.span(),
            doc: def.doc.clone(),
        });
        Ok(kir::TypeDefinition {
            id,
            name: def.name.clone(),
            ty: ty?,
        })
    }

    fn ty(&self, ty: &sir::Type) -> Result<kir::Type> {
        Ok(match ty {
            sir::Type::Builtin(b) => kir::Type::Builtin(b.clone()),
            sir::Type::Variable(var) => kir::Type::Variable(self.resolve_type(var)?),
        })
    }

    fn expression(&self, expr: &sir::Expression) -> Result<kir::Expression> {
        let kind = match &expr.kind {
            sir::ExpressionKind::Variable(var) => {
                kir::ExpressionKind::Variable(self.resolve_expr(var)?)
            }
            sir::ExpressionKind::Constant(c) => kir::ExpressionKind::Constant(match c {
                sir::Constant::Bool(b) => kir::Constant::Bool(b.clone()),
                sir::Constant::Number(n) => kir::Constant::Number(n.clone()),
                sir::Constant::Character(c) => kir::Constant::Character(c.clone()),
            }),
            sir::ExpressionKind::Typed { expr, ty } => {
                let (expr, ty) = self.expression(expr).combine(self.ty(ty))?;
                kir::ExpressionKind::Typed {
                    expr: Box::new(expr),
                    ty,
                }
            }
        };
        Ok(kir::Expression {
            kind,
            span: expr.span,
        })
    }
}

/// the name of the module a source makes: a file named after its stem, an
/// input of the TUI after its name (`input 3` is `input_3`)
fn module_name(source: &SourceId) -> String {
    match source {
        SourceId::File(path) => path
            .file_stem()
            .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned()),
        SourceId::Url(url) => url.replace(' ', "_"),
        SourceId::Repl => "repl".to_string(),
        SourceId::Unknown => "unknown".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::lowering::Lowerer;
    use crate::parser::Parser;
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

    /// the last command of `src`
    fn last(src: &str) -> kir::CommandKind {
        resolve(src).commands.pop().expect("a command").kind
    }

    /// the errors of `src` resolved alone
    fn errors(src: &str) -> Errors {
        resolve_in(&mut Resolver::default(), SourceId::Repl, src).errors
    }

    /// the expression definition `item` of the module `module`
    fn expr_id(module: u32, item: u32) -> kir::ExprId {
        kir::ExprId {
            module: kir::ModuleId(module),
            item,
        }
    }

    /// the type definition `item` of the module `module`
    fn type_id(module: u32, item: u32) -> kir::TypeId {
        kir::TypeId {
            module: kir::ModuleId(module),
            item,
        }
    }

    /// the span `range`
    fn span(range: Range<usize>) -> Span {
        Span::new(range.start, range.end)
    }

    /// a use of `name` at `range`, resolved to `id`
    fn reference<I>(name: &str, id: I, range: Range<usize>) -> kir::Node<kir::Identifier<I>> {
        kir::Node {
            value: kir::Identifier {
                name: name.to_string(),
                id,
            },
            span: span(range),
        }
    }

    /// the expression `kind` at `range`
    fn expr(kind: kir::ExpressionKind, range: Range<usize>) -> kir::Expression {
        kir::Expression {
            kind,
            span: span(range),
        }
    }

    /// a use of the expression definition `id`, named `name`, at `range`
    fn var_e(name: &str, id: u32, range: Range<usize>) -> kir::Expression {
        let var = reference(name, expr_id(0, id), range.clone());
        expr(kir::ExpressionKind::Variable(var), range)
    }

    /// a use of the type definition `id`, named `name`, at `range`
    fn var_t(name: &str, id: u32, range: Range<usize>) -> kir::Type {
        kir::Type::Variable(reference(name, type_id(0, id), range))
    }

    #[test]
    fn uses_resolved_to_their_definition() {
        let cases = [
            (
                "Def x := 1.\nEval x.",
                kir::CommandKind::Eval(var_e("x", 0, 17..18)),
            ),
            (
                "Type T := nat.\nDef x := 1.\nEval x : T.",
                kir::CommandKind::Eval(expr(
                    kir::ExpressionKind::Typed {
                        expr: Box::new(var_e("x", 0, 32..33)),
                        ty: var_t("T", 0, 36..37),
                    },
                    32..37,
                )),
            ),
            // `help` takes both kinds
            (
                "Def x := 1.\nHelp x.",
                kir::CommandKind::Help(reference("x", expr_id(0, 0).into(), 17..18)),
            ),
            (
                "Type T := nat.\nHelp T.",
                kir::CommandKind::Help(reference("T", type_id(0, 0).into(), 20..21)),
            ),
        ];
        for (src, expected) in cases {
            assert_eq!(last(src), expected, "{src}");
        }
    }

    #[test]
    fn ids_per_kind() {
        let module = resolve("Type T := nat.\nDef x := 1.\nType U := nat.\nDef y := 2.");
        let names: Vec<_> = module
            .defs
            .iter()
            .map(|(id, info)| (*id, info.name.value.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                (type_id(0, 0).into(), "T"),
                (type_id(0, 1).into(), "U"),
                (expr_id(0, 0).into(), "x"),
                (expr_id(0, 1).into(), "y"),
            ]
        );
    }

    #[test]
    fn definitions_with_their_documentation() {
        let module = resolve("(** the answer *)\nDef a := 42.\n(* not a doc *)\nType T := nat.");
        let a = &module.defs[&expr_id(0, 0).into()];
        assert_eq!(
            a.name,
            kir::Node {
                value: "a".to_string(),
                span: span(22..23)
            }
        );
        assert_eq!(a.span, span(22..29));
        assert_eq!(a.doc, Some(vec!["the answer".to_string()].into()));
        assert_eq!(module.defs[&type_id(0, 0).into()].doc, None);
    }

    #[test]
    fn redefinition_gets_a_new_id() {
        // the body of the second `a` refers to the first one
        let module = resolve("Def a := 1.\nDef a := a.\nEval a.");
        let kir::CommandKind::ExpressionDefinition(second) = &module.commands[1].kind else {
            panic!("not a definition")
        };
        assert_eq!(
            second.pattern,
            kir::Pattern::Variable(reference("a", expr_id(0, 1), 16..17))
        );
        assert_eq!(second.body, var_e("a", 0, 21..22));
        assert_eq!(
            module.commands[2].kind,
            kir::CommandKind::Eval(var_e("a", 1, 29..30))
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
    fn command_with_an_error_left_out_without_cascade() {
        let resolved = resolve_in(
            &mut Resolver::default(),
            SourceId::Repl,
            "Def a := x.\nEval a.",
        );
        assert_eq!(resolved.errors.len(), 1);
        assert_eq!(resolved.value.commands.len(), 1);
    }

    #[test]
    fn a_file_makes_a_module() {
        let mut resolver = Resolver::default();
        let source = SourceId::File(PathBuf::from("dir/answer.st"));
        let kir = resolve_in(&mut resolver, source, "(** m *)\n\nDef a := 42.").value;
        let module = resolver.module(kir.id);
        assert_eq!(module.name, "answer");
        assert_eq!(module.parent, None);
        assert_eq!(module.doc, Some(vec!["m".to_string()].into()));
        assert_eq!(resolver.path(kir.id), "answer");
    }

    #[test]
    fn names_of_the_modules() {
        let cases = [
            (SourceId::Url("input 3".into()), "input_3"),
            (SourceId::Repl, "repl"),
            (SourceId::Unknown, "unknown"),
        ];
        for (source, name) in cases {
            assert_eq!(module_name(&source), name);
        }
    }

    #[test]
    fn path_through_the_parents() {
        let mut resolver = Resolver::default();
        let parent = resolve_in(&mut resolver, SourceId::Url("a".into()), "").value;
        let child = resolve_in(&mut resolver, SourceId::Url("b".into()), "").value;
        resolver.modules[child.id.0 as usize].info.parent = Some(parent.id);
        assert_eq!(resolver.path(child.id), "a.b");
    }

    #[test]
    fn the_project_grows_with_each_file() {
        let mut resolver = Resolver::builder().build();
        let file = SourceId::File(PathBuf::from("first.st"));
        let first = resolve_in(&mut resolver, file, "Def a := 1.");
        // inputs of the TUI: a module each, importing the previous ones
        let second = resolve_in(&mut resolver, SourceId::Repl, "Def b := a.");
        let third = resolve_in(&mut resolver, SourceId::Repl, "Def b := 2.\nEval b.");

        assert!(first.is_ok() && second.is_ok() && third.is_ok());
        // a module per file, even from the same source
        assert_ne!(second.value.id, third.value.id);
        // each file makes a module: `b` is the first definition of the second
        let b = expr_id(1, 0).into();
        assert_eq!(resolver.def(b).name.value, "b");
        // each file only has its own definitions
        let ids = |module: &kir::Module| module.defs.keys().copied().collect::<Vec<_>>();
        assert_eq!(ids(&first.value), [expr_id(0, 0).into()]);
        assert_eq!(ids(&second.value), [b]);
        // a redefinition in a later input: the earlier id stays valid
        assert_eq!(ids(&third.value), [expr_id(2, 0).into()]);
        assert_eq!(resolver.def(b).name.value, "b");
        assert_eq!(
            third.value.commands[1].kind,
            kir::CommandKind::Eval(expr(
                kir::ExpressionKind::Variable(reference("b", expr_id(2, 0), 17..18)),
                17..18
            ))
        );
    }
}
