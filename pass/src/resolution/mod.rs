//! `sir` → `kir`, for every file of a project (stdlib, files, REPL inputs),
//! the first pass between them: every expression and type definition gets a
//! `DefId`, unique in the project, and every use is resolved to the
//! definition it refers to: the last one with that name, before it.

mod error;

use crate::{Checked, CheckedResult, Partial};
use errors::{Errors, Message, ResultErrors as _};
use ir::location::{SourceId, Spanned};
use ir::{kir, sir};
use std::collections::HashMap;

type Result<T> = std::result::Result<T, Errors>;

// ============================================================================
// Resolver
// ============================================================================

/// lowers the files of a project; it grows with each file: the sources, the
/// definitions and the names visible after it
#[derive(Debug, Default, Clone)]
pub struct Resolver {
    /// file of each source
    files: HashMap<SourceId, kir::FileId>,
    /// every definition, indexed by `DefId`
    defs: Vec<kir::DefInfo>,
    /// the definition each name refers to at this point: the last one
    scope: HashMap<String, kir::DefId>,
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
    pub fn def(&self, id: kir::DefId) -> &kir::DefInfo {
        &self.defs[id.0]
    }

    /// resolve every command of `file`; a command with an unknown name is
    /// left out, with its errors
    pub fn run(&mut self, file: &Checked<sir::File>) -> CheckedResult<kir::File> {
        let id = self.file(&file.source);
        let first = self.defs.len();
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
        let defs = (first..self.defs.len())
            .map(|i| (kir::DefId(i), self.defs[i].clone()))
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

    /// a new definition, visible after it
    fn define(&mut self, info: kir::DefInfo) -> kir::DefId {
        let id = kir::DefId(self.defs.len());
        self.scope.insert(info.name.value.clone(), id);
        self.defs.push(info);
        id
    }

    /// the definition `var` refers to, of `kind` (any kind for `None`)
    fn resolve(
        &self,
        var: &sir::Node<String>,
        kind: Option<kir::DefKind>,
    ) -> Result<kir::Node<kir::Identifier>> {
        match self.scope.get(&var.value) {
            Some(id) if kind.is_none_or(|kind| self.def(*id).kind == kind) => Ok(kir::Node {
                value: kir::Identifier {
                    name: var.value.clone(),
                    id: *id,
                },
                span: var.span(),
            }),
            // one scope for both kinds: a definition of the other kind hides it
            found => {
                let hidden_by = found.map(|id| self.def(*id).kind);
                Err(error::variable_not_found(&var.value, kind, hidden_by, var.span()).into())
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
            sir::CommandKind::Help(var) => kir::CommandKind::Help(self.resolve(var, None)?),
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
        let id = self.define(kir::DefInfo {
            name: name.clone(),
            kind: kir::DefKind::Expression,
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
        let id = self.define(kir::DefInfo {
            name: def.name.clone(),
            kind: kir::DefKind::Type,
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
            sir::Type::Variable(var) => {
                kir::Type::Variable(self.resolve(var, Some(kir::DefKind::Type))?)
            }
        })
    }

    fn expression(&self, expr: &sir::Expression) -> Result<kir::Expression> {
        let kind = match &expr.kind {
            sir::ExpressionKind::Variable(var) => {
                kir::ExpressionKind::Variable(self.resolve(var, Some(kir::DefKind::Expression))?)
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
    use std::path::PathBuf;

    /// lex, parse, lower and resolve `src`, a file of `source`, with
    /// `resolver`
    fn lower_in(resolver: &mut Resolver, source: SourceId, src: &str) -> Partial<kir::File> {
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

    /// `src` lowered alone, without error
    fn lower(src: &str) -> kir::File {
        let lowered = lower_in(&mut Resolver::default(), SourceId::Repl, src);
        assert!(lowered.is_ok(), "{} errors in {src}", lowered.errors.len());
        lowered.value
    }

    /// the last command of `src`
    fn last(src: &str) -> kir::CommandKind {
        lower(src).commands.pop().expect("a command").kind
    }

    fn eval(src: &str) -> kir::Expression {
        match last(src) {
            kir::CommandKind::Eval(expr) => expr,
            kind => panic!("not an eval: {kind:?}"),
        }
    }

    /// a use of `name` at `start`, resolved to the definition `id`
    fn reference(name: &str, id: usize, start: usize) -> kir::Node<kir::Identifier> {
        kir::Node {
            value: kir::Identifier {
                name: name.to_string(),
                id: kir::DefId(id),
            },
            span: Span::new(start, start + name.len()),
        }
    }

    fn name(name: &str, start: usize) -> kir::Node<String> {
        kir::Node {
            value: name.to_string(),
            span: Span::new(start, start + name.len()),
        }
    }

    /// error codes of `src` lowered alone
    fn codes(src: &str) -> Vec<i32> {
        let lowered = lower_in(&mut Resolver::default(), SourceId::Repl, src);
        (&lowered.errors)
            .into_iter()
            .map(|err| err.code())
            .collect()
    }

    #[test]
    fn command_span_includes_keyword_and_dot() {
        let file = lower("Def x := 1.\nEval x.");
        assert_eq!(file.commands[0].span(), Span::new(0, 11));
        assert_eq!(file.commands[1].span(), Span::new(12, 19));
    }

    #[test]
    fn use_resolved_to_its_definition() {
        let expr = eval("Def x := 1.\nEval x.");
        assert_eq!(
            expr.kind,
            kir::ExpressionKind::Variable(reference("x", 0, 17))
        );
        assert_eq!(expr.span(), Span::new(17, 18));
    }

    #[test]
    fn constants() {
        let number = eval("Eval 42.");
        assert_eq!(
            number.kind,
            kir::ExpressionKind::Constant(kir::Constant::Number(kir::Node {
                value: 42u8.into(),
                span: Span::new(5, 7)
            }))
        );
        let builtin = eval("Eval __Constant_true__.");
        assert_eq!(
            builtin.kind,
            kir::ExpressionKind::Constant(kir::Constant::Builtin(kir::Node {
                value: kir::expression::constant::BuiltinConstant::True,
                span: Span::new(5, 22)
            }))
        );
        let character = eval("Eval 'c'.");
        assert_eq!(
            character.kind,
            kir::ExpressionKind::Constant(kir::Constant::Character(kir::Node {
                value: 'c',
                span: Span::new(5, 8)
            }))
        );
    }

    #[test]
    fn parentheses_dropped_span_kept() {
        let expr = eval("Def x := 1.\nEval (x).");
        assert_eq!(
            expr.kind,
            kir::ExpressionKind::Variable(reference("x", 0, 18))
        );
        assert_eq!(expr.span(), Span::new(17, 20));
    }

    #[test]
    fn typed_expression() {
        let expr = eval("Type T := __Type_Nat__.\nDef x := 1.\nEval x : T.");
        assert_eq!(expr.span(), Span::new(41, 46));
        let kir::ExpressionKind::Typed { expr: inner, ty } = expr.kind else {
            panic!("not typed: {:?}", expr.kind)
        };
        assert_eq!(
            inner.kind,
            kir::ExpressionKind::Variable(reference("x", 1, 41))
        );
        assert_eq!(ty, kir::Type::Variable(reference("T", 0, 45)));
    }

    #[test]
    fn keywords_merged() {
        assert!(matches!(last("$ 1."), kir::CommandKind::Eval(_)));
        assert!(matches!(last("?: 1."), kir::CommandKind::TypeOf(_)));
        assert!(matches!(
            last("Def x := 1.\n? x."),
            kir::CommandKind::Help(_)
        ));
        assert!(matches!(
            last("Ty T := __Type_Nat__."),
            kir::CommandKind::TypeDefinition(_)
        ));
        let file = lower("Def a := 1.\nDefinition b := 2.");
        assert_eq!(file.commands.len(), 2);
    }

    #[test]
    fn comments_dropped() {
        let commented = eval("Eval (* one *) 1 (* still one *).");
        assert_eq!(
            commented.kind,
            kir::ExpressionKind::Constant(kir::Constant::Number(kir::Node {
                value: 1u8.into(),
                span: Span::new(15, 16)
            }))
        );
        // a comment is not documentation
        let file = lower("(* not a doc *)\nDef a := 1.");
        assert_eq!(file.defs[&kir::DefId(0)].doc, None);
    }

    #[test]
    fn typeof_and_help() {
        assert!(matches!(last("TypeOf 1."), kir::CommandKind::TypeOf(_)));
        assert_eq!(
            last("Def x := 1.\nHelp x."),
            kir::CommandKind::Help(reference("x", 0, 17))
        );
    }

    #[test]
    fn expression_definition() {
        let file = lower("(** the answer *)\nDef a : __Type_Nat__ := 42.");
        let kir::CommandKind::ExpressionDefinition(def) = &file.commands[0].kind else {
            panic!("not a definition")
        };
        let id = kir::DefId(0);
        assert_eq!(def.pattern, kir::Pattern::Variable(reference("a", 0, 22)));
        assert!(def.ty.is_some());
        // the tables of the file
        let info = &file.defs[&id];
        assert_eq!(info.name, name("a", 22));
        assert_eq!(info.kind, kir::DefKind::Expression);
        assert_eq!(info.span, def.span());
        assert_eq!(
            info.doc,
            Some(kir::Documentation::from(vec!["the answer".to_string()]))
        );
    }

    #[test]
    fn type_definition() {
        let kir::CommandKind::TypeDefinition(def) = last("Type T := __Type_Nat__.") else {
            panic!("not a type definition")
        };
        assert_eq!(def.name, name("T", 5));
        assert_eq!(
            def.ty,
            kir::Type::Builtin(kir::Node {
                value: kir::ty::BuiltinType::Nat,
                span: Span::new(10, 22)
            })
        );
        assert_eq!(lower("Type T := __Type_Nat__.").defs[&def.id].doc, None);
    }

    #[test]
    fn redefinition_gets_a_new_id() {
        // the body of the second `a` refers to the first one
        let file = lower("Def a := 1.\nDef a := a.\nEval a.");
        let kir::CommandKind::ExpressionDefinition(second) = &file.commands[1].kind else {
            panic!("not a definition")
        };
        assert_eq!(
            second.pattern,
            kir::Pattern::Variable(reference("a", 1, 16))
        );
        assert_eq!(
            second.body.kind,
            kir::ExpressionKind::Variable(reference("a", 0, 21))
        );
        let kir::CommandKind::Eval(expr) = &file.commands[2].kind else {
            panic!("not an eval")
        };
        assert_eq!(
            expr.kind,
            kir::ExpressionKind::Variable(reference("a", 1, 29))
        );
    }

    #[test]
    fn unknown_names() {
        assert_eq!(codes("Eval x."), [301]);
        assert_eq!(codes("Help y."), [301]);
        assert_eq!(codes("Def a : U := 1 : V."), [301, 301]);
        // a use before its definition
        assert_eq!(codes("Eval a.\nDef a := 1."), [301]);
    }

    #[test]
    fn names_of_the_wrong_kind() {
        assert_eq!(codes("Type T := __Type_Nat__.\nEval T."), [301]);
        assert_eq!(codes("Def a := 1.\nDef b : a := 1."), [301]);
        // `Help` takes both
        assert_eq!(codes("Type T := __Type_Nat__.\nHelp T."), []);
    }

    #[test]
    fn command_with_an_error_left_out_without_cascade() {
        let lowered = lower_in(
            &mut Resolver::default(),
            SourceId::Repl,
            "Def a := x.\nEval a.",
        );
        assert_eq!(lowered.errors.len(), 1);
        assert_eq!(lowered.value.commands.len(), 1);
    }

    #[test]
    fn name_hidden_by_the_other_kind() {
        let lowered = lower_in(
            &mut Resolver::builder().build(),
            SourceId::Repl,
            "Type N := __Type_Nat__.\nDef N := 1.\nDef x : N := 2.",
        );
        let text = (&lowered.errors)
            .into_iter()
            .map(|err| format!("{err:?}"))
            .collect::<String>();
        assert!(text.contains("hidden by an expression"), "{text}");
    }

    #[test]
    fn the_project_grows_with_each_file() {
        let mut resolver = Resolver::builder().build();
        let stdlib = SourceId::File(PathBuf::from("stdlib.st"));
        let first = lower_in(&mut resolver, stdlib.clone(), "Def a := 1.");
        let second = lower_in(&mut resolver, SourceId::Repl, "Def b := a.");
        let third = lower_in(&mut resolver, SourceId::Repl, "Eval b.");

        assert!(first.is_ok() && second.is_ok() && third.is_ok());
        assert_ne!(first.value.file, second.value.file);
        assert_eq!(second.value.file, third.value.file);
        assert_eq!(resolver.def(kir::DefId(1)).name.value, "b");
        assert_eq!(resolver.def(kir::DefId(1)).file, second.value.file);
        // each file only has its own definitions
        assert_eq!(
            first.value.defs.keys().copied().collect::<Vec<_>>(),
            [kir::DefId(0)]
        );
        assert_eq!(
            second.value.defs.keys().copied().collect::<Vec<_>>(),
            [kir::DefId(1)]
        );
        assert!(third.value.defs.is_empty());
    }
}
