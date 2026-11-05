//! `sir` → `kir`, for every file of a project (stdlib, files, REPL inputs),
//! the first pass between them: every expression and type definition gets a
//! id (`ExprId`, `TypeId`), unique in the project for its kind, and every use is resolved to the
//! definition it refers to: the last one with that name, before it.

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

/// resolves the files of a project; it grows with each file: the sources,
/// the definitions and the names visible after it
#[derive(Debug, Default, Clone)]
pub struct Resolver {
    /// file of each source
    files: HashMap<SourceId, kir::FileId>,
    /// every expression definition, indexed by `ExprId`
    exprs: Vec<kir::DefInfo>,
    /// every type definition, indexed by `TypeId`
    types: Vec<kir::DefInfo>,
    /// the definition each name refers to at this point, of any kind (one
    /// namespace): the last one
    scope: HashMap<String, kir::DefRef>,
    /// print the `kir`; set again by `Stdlib::debug` once the stdlib is loaded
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
            kir::DefRef::Expr(id) => &self.exprs[id.0],
            kir::DefRef::Type(id) => &self.types[id.0],
        }
    }

    /// resolve every command of `file`; a command with an unknown name is
    /// left out, with its errors
    pub fn run(&mut self, file: &Checked<sir::File>) -> CheckedResult<kir::File> {
        let id = self.file(&file.source);
        let (first_expr, first_type) = (self.exprs.len(), self.types.len());
        let commands: Partial<Vec<_>> = file
            .commands
            .iter()
            .map(|cmd| match self.command(cmd, id) {
                Ok(cmd) => Partial::ok(Some(cmd)),
                Err(errs) => Partial::ok(None).with_errors(
                    errs.into_iter()
                        .map(|err| err.with_recovery(Message::text("the command is left out"))),
                ),
            })
            .collect();
        // the definitions made by this file
        let exprs = (first_expr..self.exprs.len()).map(|i| kir::ExprId(i).into());
        let types = (first_type..self.types.len()).map(|i| kir::TypeId(i).into());
        let defs = exprs
            .chain(types)
            .map(|id| (id, self.def(id).clone()))
            .collect();
        commands
            .map(|commands| kir::File {
                file: id,
                commands: commands.into_iter().flatten().collect(),
                defs,
            })
            .check_debug(self.debug)
    }

    /// the `FileId` of `source`, given the first time it is seen
    fn file(&mut self, source: &SourceId) -> kir::FileId {
        if let Some(id) = self.files.get(source) {
            return *id;
        }
        let id = kir::FileId(self.files.len() as u32);
        self.files.insert(source.clone(), id);
        id
    }

    /// a new expression definition, visible after it
    fn define_expr(&mut self, info: kir::DefInfo) -> kir::ExprId {
        let id = kir::ExprId(self.exprs.len());
        self.scope.insert(info.name.value.clone(), id.into());
        self.exprs.push(info);
        id
    }

    /// a new type definition, visible after it
    fn define_type(&mut self, info: kir::DefInfo) -> kir::TypeId {
        let id = kir::TypeId(self.types.len());
        self.scope.insert(info.name.value.clone(), id.into());
        self.types.push(info);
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
    fn command(&mut self, cmd: &sir::Command, file: kir::FileId) -> Result<kir::Command> {
        let kind = match &cmd.kind {
            sir::CommandKind::ExpressionDefinition(def) => kir::CommandKind::ExpressionDefinition(
                Box::new(self.expression_definition(def, file)?),
            ),
            sir::CommandKind::TypeDefinition(def) => {
                kir::CommandKind::TypeDefinition(self.type_definition(def, file)?)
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
        file: kir::FileId,
    ) -> Result<kir::ExpressionDefinition> {
        let body = self
            .expression(&def.body)
            .combine(def.ty.as_ref().map(|ty| self.ty(ty)).transpose());
        let sir::Pattern::Variable(name) = &def.pattern;
        let id = self.define_expr(kir::DefInfo {
            name: name.clone(),
            file,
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

    fn type_definition(
        &mut self,
        def: &sir::TypeDefinition,
        file: kir::FileId,
    ) -> Result<kir::TypeDefinition> {
        let ty = self.ty(&def.ty);
        let id = self.define_type(kir::DefInfo {
            name: def.name.clone(),
            file,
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
                sir::Constant::Bool(b) => kir::Constant::Builtin(kir::Node {
                    value: b.value.into(),
                    span: b.span,
                }),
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
    fn resolve_in(resolver: &mut Resolver, source: SourceId, src: &str) -> Partial<kir::File> {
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
    fn resolve(src: &str) -> kir::File {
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
    fn var_e(name: &str, id: usize, range: Range<usize>) -> kir::Expression {
        let var = reference(name, kir::ExprId(id), range.clone());
        expr(kir::ExpressionKind::Variable(var), range)
    }

    /// a use of the type definition `id`, named `name`, at `range`
    fn var_t(name: &str, id: usize, range: Range<usize>) -> kir::Type {
        kir::Type::Variable(reference(name, kir::TypeId(id), range))
    }

    #[test]
    fn uses_resolved_to_their_definition() {
        let cases = [
            (
                "Def x := 1.\nEval x.",
                kir::CommandKind::Eval(var_e("x", 0, 17..18)),
            ),
            (
                "Type T := __Type_Nat__.\nDef x := 1.\nEval x : T.",
                kir::CommandKind::Eval(expr(
                    kir::ExpressionKind::Typed {
                        expr: Box::new(var_e("x", 0, 41..42)),
                        ty: var_t("T", 0, 45..46),
                    },
                    41..46,
                )),
            ),
            // `help` takes both kinds
            (
                "Def x := 1.\nHelp x.",
                kir::CommandKind::Help(reference("x", kir::ExprId(0).into(), 17..18)),
            ),
            (
                "Type T := __Type_Nat__.\nHelp T.",
                kir::CommandKind::Help(reference("T", kir::TypeId(0).into(), 29..30)),
            ),
        ];
        for (src, expected) in cases {
            assert_eq!(last(src), expected, "{src}");
        }
    }

    #[test]
    fn ids_per_kind() {
        let file =
            resolve("Type T := __Type_Nat__.\nDef x := 1.\nType U := __Type_Nat__.\nDef y := 2.");
        let names: Vec<_> = file
            .defs
            .iter()
            .map(|(id, info)| (*id, info.name.value.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                (kir::TypeId(0).into(), "T"),
                (kir::TypeId(1).into(), "U"),
                (kir::ExprId(0).into(), "x"),
                (kir::ExprId(1).into(), "y"),
            ]
        );
    }

    #[test]
    fn definitions_with_their_documentation() {
        let file =
            resolve("(** the answer *)\nDef a := 42.\n(* not a doc *)\nType T := __Type_Nat__.");
        let a = &file.defs[&kir::ExprId(0).into()];
        assert_eq!(
            a.name,
            kir::Node {
                value: "a".to_string(),
                span: span(22..23)
            }
        );
        assert_eq!(a.span, span(22..29));
        assert_eq!(a.doc, Some(vec!["the answer".to_string()].into()));
        assert_eq!(file.defs[&kir::TypeId(0).into()].doc, None);
    }

    #[test]
    fn redefinition_gets_a_new_id() {
        // the body of the second `a` refers to the first one
        let file = resolve("Def a := 1.\nDef a := a.\nEval a.");
        let kir::CommandKind::ExpressionDefinition(second) = &file.commands[1].kind else {
            panic!("not a definition")
        };
        assert_eq!(
            second.pattern,
            kir::Pattern::Variable(reference("a", kir::ExprId(1), 16..17))
        );
        assert_eq!(second.body, var_e("a", 0, 21..22));
        assert_eq!(
            file.commands[2].kind,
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
            ("Type T := __Type_Nat__.\nEval T.", &[303]),
            ("Def a := 1.\nDef b : a := 1.", &[303]),
            // the last definition of `N` is an expression
            (
                "Type N := __Type_Nat__.\nDef N := 1.\nDef x : N := 2.",
                &[303],
            ),
            ("Def a := 1.\nType a := __Type_Nat__.\nEval a.", &[303]),
        ];
        for (src, codes) in cases {
            let found: Vec<_> = (&errors(src)).into_iter().map(|err| err.code()).collect();
            assert_eq!(found, codes, "{src}");
        }
    }

    #[test]
    fn wrong_kind_says_what_the_name_is() {
        let text = format!("{:?}", errors("Type T := __Type_Nat__.\nEval T."));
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
    fn the_project_grows_with_each_file() {
        let mut resolver = Resolver::builder().build();
        let stdlib = SourceId::File(PathBuf::from("stdlib.st"));
        let first = resolve_in(&mut resolver, stdlib.clone(), "Def a := 1.");
        let second = resolve_in(&mut resolver, SourceId::Repl, "Def b := a.");
        let third = resolve_in(&mut resolver, SourceId::Repl, "Eval b.");

        assert!(first.is_ok() && second.is_ok() && third.is_ok());
        assert_ne!(first.value.file, second.value.file);
        assert_eq!(second.value.file, third.value.file);
        let b = kir::ExprId(1).into();
        assert_eq!(resolver.def(b).name.value, "b");
        assert_eq!(resolver.def(b).file, second.value.file);
        // each file only has its own definitions
        let ids = |file: &kir::File| file.defs.keys().copied().collect::<Vec<_>>();
        assert_eq!(ids(&first.value), [kir::ExprId(0).into()]);
        assert_eq!(ids(&second.value), [b]);
        assert!(third.value.defs.is_empty());
    }
}
