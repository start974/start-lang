//! `kir` → `tir`: every expression gets its type, every variable its unique
//! identifier (`a@0`).

use crate::{Checked, CheckedResult, Partial, Pass};
use errors::{Errors, Message, ResultErrors as _};

mod builder;
pub use builder::Builder;
mod error;

use ir::kir::{Documented as _, Named as _};
use ir::location::{Span, Spanned as _};
use ir::{kir, tir};
use std::collections::HashMap;

/// types the modules one after the other: the definitions of the previous
/// modules (the previous inputs of the TUI) are kept, by id
#[allow(deprecated)] // `tir::DefId`, see `defs`
#[derive(Debug, Default, Clone)]
pub struct Typer {
    /// every definition typed; a use of a definition missing here is a use of
    /// one whose typing failed
    /// by `tir::DefId` (deprecated) until `DefInfo` goes (step 4)
    defs: HashMap<tir::DefId, tir::DefInfo>,
    /// print the `tir`
    debug: bool,
}

type Result<T, E = Errors> = std::result::Result<T, E>;

#[allow(deprecated)] // `tir::DefId`, see `defs`
impl Typer {
    /// every definition typed, in no order
    pub fn defs(&self) -> impl Iterator<Item = &tir::DefInfo> {
        self.defs.values()
    }
}

#[allow(deprecated)] // `tir::DefId`, see `defs`
impl Pass for Typer {
    type Builder = Builder;
    /// a program, and its module to type
    type Input<'i> = Checked<(kir::Program, kir::ModuleId)>;
    type Output<'o> = tir::Module;

    /// type every command of the module `id` of `program`: the commands that
    /// typed, and every error; going back to the state before a module with
    /// errors is up to the caller (the TUI)
    fn run(
        &mut self,
        input: &Checked<(kir::Program, kir::ModuleId)>,
    ) -> CheckedResult<tir::Module> {
        let (program, id) = &**input;
        let module = program.module(*id);
        let typed: Partial<Vec<_>> = module
            .commands()
            .iter()
            .map(|cmd| match self.command(cmd, module) {
                Ok(cmd) => Partial::ok(cmd),
                Err(errs) => Partial::ok(None).with_errors(
                    errs.into_iter()
                        .map(|err| err.with_recovery(Message::text("the command is left out"))),
                ),
            })
            .collect();
        typed
            .map(|commands| tir::Module {
                id: module.id(),
                commands: commands.into_iter().flatten().collect(),
            })
            .check_debug(self.debug)
    }
}

#[allow(deprecated)] // `tir::DefId`, see `defs`
impl Typer {
    /// type one command of `module`; `None` for a command that leaves
    /// nothing to run
    fn command(
        &mut self,
        cmd: &kir::Command,
        module: &kir::Module,
    ) -> Result<Option<tir::Command>> {
        let kind = match cmd.kind() {
            kir::CommandKind::DefineExpr(id) => tir::CommandKind::ExpressionDefinition(Box::new(
                self.definition(*id, &module[*id])?,
            )),
            kir::CommandKind::DefineType(id) => {
                let def = &module[*id];
                let ty = def.ty().expect("a `DefineType` is resolved");
                let ty = self.ty(ty)?;
                self.bind((*id).into(), ty, def.name(), def.doc());
                return Ok(None);
            }
            kir::CommandKind::Eval(expr) => tir::CommandKind::Eval(self.expression(expr)?),
            kir::CommandKind::TypeOf(expr) => tir::CommandKind::TypeOf(self.expression(expr)?),
            kir::CommandKind::HelpType(var) => self.help(var.value, var.span)?,
            kir::CommandKind::HelpExpr(var) => self.help(var.value, var.span)?,
        };
        Ok(Some(tir::Command { kind }))
    }

    /// the help on the definition `id`, asked at `span`
    fn help<I>(&self, id: I, span: Span) -> Result<tir::CommandKind>
    where
        I: Into<tir::DefId>,
    {
        Ok(tir::CommandKind::Help(tir::Help {
            def: self.def(id)?.clone(),
            span,
        }))
    }

    /// the definition `id`; none, silently, for a definition whose typing
    /// failed (already reported): the resolution resolved every name
    fn def(&self, id: impl Into<tir::DefId>) -> Result<&tir::DefInfo> {
        self.defs
            .get(&id.into())
            .ok_or_else(|| std::iter::empty().collect())
    }

    /// the use `var` of a definition, named
    fn identifier<I>(&self, var: &kir::Node<I>) -> Result<tir::Node<tir::Identifier<I>>>
    where
        I: Copy + Into<tir::DefId>,
    {
        Ok(tir::Node {
            value: tir::Identifier {
                name: self.def(var.value)?.id.name.clone(),
                id: var.value,
            },
            span: var.span,
        })
    }

    /// add the definition `id`, of type `ty`, with its documentation
    fn bind(&mut self, id: tir::DefId, ty: tir::Type, name: &str, doc: &kir::Documentation) {
        self.defs.insert(
            id,
            tir::DefInfo {
                id: tir::Identifier {
                    name: name.to_string(),
                    id,
                },
                ty,
                doc: (!doc.is_empty()).then(|| doc.clone()),
            },
        );
    }

    /// `expr` restricted to `ty`; a mismatch is reported on `expr`, the thing
    /// to change
    fn restrict(expr: tir::Expression, ty: tir::Type) -> Result<tir::Expression> {
        if expr.ty.is_compatible(&ty) {
            Ok(tir::Expression { ty, ..expr })
        } else {
            Err(error::unexpected_type(&ty, &expr.ty, expr.span).into())
        }
    }

    /// convert constant
    fn constant(constant: &kir::Constant) -> tir::Constant {
        match constant {
            kir::Constant::Number(n) => tir::Constant::Nat(n.value.clone()),
            kir::Constant::Character(c) => tir::Constant::Char(c.value),
            kir::Constant::Bool(b) => tir::Constant::Bool(b.value),
        }
    }

    /// convert expression
    fn expression(&self, expression: &kir::Expression) -> Result<tir::Expression> {
        let (kind, ty) = match expression.kind() {
            kir::ExpressionKind::Constant(c) => {
                let c = Self::constant(c);
                let ty = c.ty();
                (tir::ExpressionKind::Constant(c), ty)
            }
            kir::ExpressionKind::Variable(var) => {
                let ty = self.def(var.value)?.ty.clone();
                (tir::ExpressionKind::Variable(self.identifier(var)?), ty)
            }
            kir::ExpressionKind::Typed { expr, ty: sir_ty } => {
                let (expr, ty) = self.expression(expr).combine(self.ty(sir_ty))?;
                let expr = Self::restrict(expr, ty)?;
                (expr.kind, expr.ty)
            }
        };
        Ok(tir::Expression {
            kind,
            ty,
            span: expression.span(),
        })
    }

    /// convert type
    fn ty(&self, ty: &kir::Type) -> Result<tir::Type> {
        match ty.kind() {
            kir::TypeKind::Builtin(builtin) => Ok(tir::Type::Builtin(builtin.value)),
            kir::TypeKind::Variable(var) => Ok(tir::Type::Alias {
                name: self.identifier(var)?.value,
                ty: Box::new(self.def(var.value)?.ty.clone()),
            }),
        }
    }

    /// type the expression definition `id` and add it, with its
    /// documentation; a definition that fails is not added
    fn definition(
        &mut self,
        id: kir::ExprId,
        def: &kir::ExprDef,
    ) -> Result<tir::ExpressionDefinition> {
        let body = def.body().expect("a `Define` is resolved");
        let (body, ty) = self
            .expression(body)
            .combine(def.ty().map(|ty| self.ty(ty)).transpose())?;
        let body = match ty {
            Some(ty) => Self::restrict(body, ty)?,
            None => body,
        };
        self.bind(id.into(), body.ty.clone(), def.name(), def.doc());
        Ok(tir::ExpressionDefinition {
            pattern: tir::Pattern::Variable(tir::Node {
                value: tir::Identifier {
                    name: def.name().to_string(),
                    id,
                },
                span: def.name_span(),
            }),
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Builder as _;
    use crate::lexer::Lexer;
    use crate::lowerer::Lowerer;
    use crate::parser::Parser;
    use crate::resolver::{Ordered, Resolver};
    use ir::location::SourceId;
    use ir::tir::ty::BuiltinType;

    /// the passes up to typing, on the inputs of one project; an input with
    /// errors is forgotten, as `compile` does
    #[derive(Default)]
    struct Session {
        program: kir::Program,
        typer: Typer,
    }

    impl Session {
        /// type `src`: the type of each command, or the error codes
        fn run(&mut self, src: &str) -> std::result::Result<Vec<String>, Vec<i32>> {
            let (program, typer) = (self.program.clone(), self.typer.clone());
            let typed = self.typed(src);
            if typed.is_err() {
                (self.program, self.typer) = (program, typer);
            }
            typed
                .map(|module| {
                    module
                        .commands
                        .iter()
                        .map(|cmd| match &cmd.kind {
                            tir::CommandKind::ExpressionDefinition(def) => {
                                format!("{:?}", def.body.ty)
                            }
                            tir::CommandKind::Eval(expr) | tir::CommandKind::TypeOf(expr) => {
                                format!("{:?}", expr.ty)
                            }
                            tir::CommandKind::Help(_) => "help".to_string(),
                        })
                        .collect()
                })
                .map_err(|errs| errs.into_iter().map(|err| err.code()).collect())
        }

        fn typed(&mut self, src: &str) -> Result<tir::Module> {
            // a module per input, named as in the TUI
            let input = self.program.modules().len();
            let tokens = Lexer::builder().build().run(src)?;
            let pir = Parser::builder()
                .source(SourceId::Url(format!("input {input}")))
                .build()
                .run(&tokens)?;
            let sir = Lowerer::builder().build().run(&pir)?;
            let kir = Resolver::<Ordered>::builder()
                .program(std::mem::take(&mut self.program))
                .build()
                .run(&sir)?;
            let tir = self.typer.run(&kir)?.into_inner();
            (self.program, _) = kir.into_inner();
            Ok(tir)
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
            type_source("Def a := 3.\nEval a.\nEval 'c'.\nEval true."),
            Ok(vec![
                builtin(BuiltinType::Nat),
                builtin(BuiltinType::Nat),
                builtin(BuiltinType::Char),
                builtin(BuiltinType::Bool)
            ])
        );
    }

    #[test]
    fn type_definitions_leave_no_command() {
        let types = type_source("Type T := char.\nDef c : T := 'x'.\nEval (c : T).");
        assert_eq!(types.map(|types| types.len()), Ok(2));
    }

    #[test]
    fn restriction_keeps_the_alias_and_the_span() {
        let mut session = Session::default();
        let module = session
            .typed("Type T := char.\nEval ('x' : T).")
            .ok()
            .unwrap();
        let tir::CommandKind::Eval(expr) = &module.commands[0].kind else {
            panic!("an Eval");
        };
        assert!(matches!(&expr.ty, tir::Type::Alias { name, .. } if name.name == "T"));
        assert_eq!(expr.ty.builtin(), BuiltinType::Char);
        // the parentheses are not in it
        assert_eq!((expr.span.start(), expr.span.end()), (22, 29));
    }

    #[test]
    fn every_type_error() {
        assert_eq!(
            type_source("Eval 3 : char.\nDef c : bool := 'x'."),
            Err(vec![302, 302])
        );
    }

    #[test]
    fn no_cascade_from_a_broken_definition() {
        // only the original errors: the uses of `a` and `b` fail silently
        assert_eq!(
            type_source("Def a : char := 1.\nEval a.\nDef b := a.\nTypeOf b.\nEval 2 : bool."),
            Err(vec![302, 302])
        );
    }

    #[test]
    fn input_forgotten_after_an_error() {
        let mut session = Session::default();
        assert!(session.run("Def a := 1.\nEval 1 : char.").is_err());
        // `a` was not kept: the input had an error
        assert_eq!(session.run("Eval a."), Err(vec![301]));
        assert!(session.run("Def a := 1.").is_ok());
        assert_eq!(session.run("Eval a."), Ok(vec![builtin(BuiltinType::Nat)]));
    }

    #[test]
    fn documentation_of_the_definitions() {
        let mut session = Session::default();
        assert!(
            session
                .run("(** the answer *) Def a := 42.\nHelp a.")
                .is_ok()
        );
        let info = session
            .typer
            .defs()
            .find(|info| info.id.name == "a")
            .unwrap();
        assert_eq!(
            info.doc.as_ref().map(|doc| doc.lines().to_vec()),
            Some(vec!["the answer".to_string()])
        );
    }

    #[test]
    fn typed_commands_kept_with_errors() {
        let mut session = Session::default();
        let tokens = Lexer::builder()
            .build()
            .run("Eval 1.\nEval 1 : char.\nTypeOf 'c'.");
        let pir = Parser::builder()
            .build()
            .run(&tokens.ok().unwrap())
            .ok()
            .unwrap();
        let sir = Lowerer::builder().build().run(&pir).ok().unwrap();
        let kir = Resolver::<Ordered>::builder()
            .program(session.program)
            .build()
            .run(&sir)
            .ok()
            .unwrap();
        let typed = Partial::from(session.typer.run(&kir));
        assert_eq!(typed.errors.len(), 1);
        assert_eq!(typed.value.commands.len(), 2);
        let recovery = (&typed.errors)
            .into_iter()
            .next()
            .and_then(|err| err.recovery());
        assert_eq!(
            recovery.map(|msg| msg.make_string(&pp::MessageTheme::default())),
            Some("the command is left out".to_string())
        );
    }
}
