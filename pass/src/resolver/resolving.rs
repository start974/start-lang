//! `ResolveForward` and `ResolveShadowed` on the nodes of the sir. A file
//! declares its definitions itself; their bodies and the expressions of the
//! commands are resolved in `ResolveShadowed`. Every step is a `Result`, with
//! the errors of every part (`combine`); a definition with errors keeps its
//! place and what was resolved of it.

use super::Result;
use super::env::Scope;
use super::error::{self, Expected};
use super::{Resolve, ResolveForward, ResolveShadowed};
use errors::all;
use errors::{Message, ResultErrors as _};
use ir::kir::{DocumentedStore as _, ExprStore as _, TypeStore as _};
use ir::location::Spanned as _;
use ir::{kir, sir};

// ============================================================================
// File
// ============================================================================

/// what a command of a file declares: the id of its definition
#[derive(Debug, Clone, Copy)]
pub enum Declared {
    Expr(kir::ExprId),
    Type(kir::TypeId),
    Nothing,
}

/// a new module, built in `scope`: its last one; taken out and defined
/// only if every command is, else it stays in `scope`, built as far as it
/// goes
impl Resolve<kir::Module> for sir::File {
    type Defined = ();

    fn open(&self, scope: &mut Scope) {
        let id = kir::ModuleId(scope.count());
        let module = kir::Module::new(id, self.source.clone());
        scope.modules().push(match &self.module_doc {
            Some(doc) => module.with_doc_of(id, doc.clone()),
            None => module,
        });
    }

    fn close(&self, scope: &mut Scope, defined: Result<()>) -> Result<kir::Module> {
        defined?;
        // only `Forward` makes one: in source order, a use is of a previous definition
        if let Err(cycle) = scope.module().order() {
            return Err(error::cycle(scope.module(), &cycle).into());
        }
        let mut module = scope.modules().pop().expect("the module of the file");
        module.define();
        Ok(module)
    }
}

/// every definition of the file declared in the module, its name in scope
/// now, or an error if it is already defined in the file; then each command
/// defined, in order; a definition declared with an error is not defined:
/// it stays declared, without body, its name not in scope
impl ResolveForward<kir::Module> for sir::File {
    type Declared = Vec<Result<Declared>>;

    fn declare(&self, scope: &mut Scope) -> Result<Self::Declared> {
        let declared = self.commands.iter().map(|cmd| match &cmd.kind {
            sir::CommandKind::ExpressionDefinition(def) => {
                let sir::Pattern::Variable(name) = &def.pattern;
                let id = declare_expr(def, scope);
                scope.once(name)?;
                scope.set_expr(&name.value, id);
                Ok(Declared::Expr(id))
            }
            sir::CommandKind::TypeDefinition(def) => {
                let id = declare_type(def, scope);
                scope.once(&def.name)?;
                scope.set_type(&def.name.value, id);
                Ok(Declared::Type(id))
            }
            sir::CommandKind::Eval(_) | sir::CommandKind::TypeOf(_) | sir::CommandKind::Help(_) => {
                Ok(Declared::Nothing)
            }
        });
        Ok(declared.collect())
    }

    fn define(&self, scope: &mut Scope, declared: Self::Declared) -> Result<()> {
        all::<_, ()>(self.commands.iter().zip(declared).map(|(cmd, declared)| {
            let defined = declared.and_then(|declared| match (&cmd.kind, declared) {
                (sir::CommandKind::ExpressionDefinition(def), Declared::Expr(id)) => {
                    define_expr(def, scope, id)
                }
                (sir::CommandKind::TypeDefinition(def), Declared::Type(id)) => {
                    define_type(def, scope, id)
                }
                _ => command(cmd, scope),
            });
            recover(cmd, defined)
        }))
    }
}

/// each command in order: a definition declared, defined,
/// then its name in scope, even with errors
impl ResolveShadowed<kir::Module> for sir::File {
    fn define_shadowed(&self, scope: &mut Scope) -> Result<()> {
        all::<_, ()>(self.commands.iter().map(|cmd| {
            let defined = match &cmd.kind {
                sir::CommandKind::ExpressionDefinition(def) => {
                    let sir::Pattern::Variable(name) = &def.pattern;
                    let id = declare_expr(def, scope);
                    let defined = define_expr(def, scope, id);
                    scope.set_expr(&name.value, id);
                    defined
                }
                sir::CommandKind::TypeDefinition(def) => {
                    let id = declare_type(def, scope);
                    let defined = define_type(def, scope, id);
                    scope.set_type(&def.name.value, id);
                    defined
                }
                _ => command(cmd, scope),
            };
            recover(cmd, defined)
        }))
    }
}

/// the errors of `cmd`, each one with what is done with it
fn recover(cmd: &sir::Command, defined: Result<()>) -> Result<()> {
    let recovery = Message::text(recovery(&cmd.kind));
    defined.map_err(|errors| {
        (errors.into_iter())
            .map(|err| err.with_recovery(recovery.clone()))
            .collect()
    })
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

// ============================================================================
// Commands
// ============================================================================

/// a command that defines nothing, its expression resolved, placed in the
/// module
fn command(cmd: &sir::Command, scope: &mut Scope) -> Result<()> {
    let command = match &cmd.kind {
        sir::CommandKind::Eval(expr) => {
            let id = fresh(expr, scope)?;
            kir::Command::eval(&*scope, id)
        }
        sir::CommandKind::TypeOf(expr) => {
            let id = fresh(expr, scope)?;
            kir::Command::type_of(&*scope, id)
        }
        sir::CommandKind::Help(var) => help(var, scope)?,
        sir::CommandKind::ExpressionDefinition(_) | sir::CommandKind::TypeDefinition(_) => {
            unreachable!("a definition declared as its kind")
        }
    };
    scope.module().command(command);
    Ok(())
}

/// `expr` resolved, the body of a new definition of the module, of a fresh
/// name; none if it has an error
fn fresh(expr: &sir::Expression, scope: &mut Scope) -> Result<kir::ExprId> {
    let body = expr.resolve_shadowed(scope)?;
    let module = scope.module();
    let id = module.declare_expr(kir::Name::Fresh, expr.span());
    module.define_expr(id, body);
    Ok(id)
}

/// `help var`: an expression, or else a type
fn help(var: &sir::Node<String>, scope: &Scope) -> Result<kir::Command> {
    match (scope.expr(var), scope.ty(var)) {
        (Ok(expr), _) => Ok(kir::Command::help_expr(scope, expr)),
        (_, Ok(ty)) => Ok(kir::Command::help_type(scope, ty)),
        (Err(_), Err(_)) => {
            Err(error::variable_not_found(&var.value, Expected::Any, var.span()).into())
        }
    }
}

// ============================================================================
// Definitions
// ============================================================================

/// `def` declared in the module being built, with its documentation
fn declare_expr(def: &sir::ExpressionDefinition, scope: &mut Scope) -> kir::ExprId {
    let sir::Pattern::Variable(name) = &def.pattern;
    let module = scope.module();
    let id = module.declare_expr(name.clone(), def.span());
    if let Some(doc) = &def.doc {
        module.set_doc_of(id, doc.clone());
    }
    id
}

/// `def`, declared as `id`, placed in the commands, typed if its type is
/// written and resolved; left out, without body, if its body is not
/// resolved: its uses are not reported again
fn define_expr(def: &sir::ExpressionDefinition, scope: &mut Scope, id: kir::ExprId) -> Result<()> {
    let command = kir::Command::define_expr(&*scope, id);
    scope.module().command(command);
    let ty = (def.ty.as_ref())
        .map(|ty| ty.resolve_shadowed(scope))
        .transpose();
    let body = def.body.resolve_shadowed(scope);
    let module = scope.module();
    let typed = ty.map(|ty| {
        if let Some(ty) = ty {
            module.type_expr(id, ty);
        }
    });
    let defined = body
        .map(|body| module.define_expr(id, body))
        .inspect_err(|_| module.leave_out_expr(id));
    // the body is kept even if only its type fails
    defined.combine(typed).map(|_| ())
}

/// as `declare_expr`, for a type
fn declare_type(def: &sir::TypeDefinition, scope: &mut Scope) -> kir::TypeId {
    let module = scope.module();
    let id = module.declare_type(def.name.clone(), def.span());
    if let Some(doc) = &def.doc {
        module.set_doc_of(id, doc.clone());
    }
    id
}

/// as `define_expr`, for a type
fn define_type(def: &sir::TypeDefinition, scope: &mut Scope, id: kir::TypeId) -> Result<()> {
    let command = kir::Command::define_type(&*scope, id);
    scope.module().command(command);
    let ty = def.ty.resolve_shadowed(scope);
    let module = scope.module();
    ty.map(|ty| module.define_type(id, ty))
        .inspect_err(|_| module.leave_out_type(id))
}

// ============================================================================
// Expressions and types
// ============================================================================

/// nothing around an expression: it gives itself
impl Resolve<kir::Expression> for sir::Expression {
    type Defined = kir::Expression;

    fn open(&self, _: &mut Scope) {}

    fn close(&self, _: &mut Scope, defined: Result<kir::Expression>) -> Result<kir::Expression> {
        defined
    }
}

/// the expression, its names resolved: it defines none
impl ResolveShadowed<kir::Expression> for sir::Expression {
    fn define_shadowed(&self, scope: &mut Scope) -> Result<kir::Expression> {
        match &self.kind {
            sir::ExpressionKind::Variable(var) => {
                let var = scope.expr(var)?;
                Ok(kir::Expression::variable(&*scope, var))
            }
            sir::ExpressionKind::Constant(c) => Ok(kir::Expression::constant(constant(c))),
            // the errors of both
            sir::ExpressionKind::Typed { expr, ty } => {
                let (expr, ty) = expr
                    .resolve_shadowed(scope)
                    .combine(ty.resolve_shadowed(scope))?;
                Ok(kir::Expression::typed(expr, ty))
            }
        }
    }
}

/// as for an expression, nothing around a type
impl Resolve<kir::Type> for sir::Type {
    type Defined = kir::Type;

    fn open(&self, _: &mut Scope) {}

    fn close(&self, _: &mut Scope, defined: Result<kir::Type>) -> Result<kir::Type> {
        defined
    }
}

/// the type, its names resolved
impl ResolveShadowed<kir::Type> for sir::Type {
    fn define_shadowed(&self, scope: &mut Scope) -> Result<kir::Type> {
        match self {
            sir::Type::Builtin(b) => Ok(kir::Type::builtin(b.clone())),
            sir::Type::Variable(var) => {
                let var = scope.ty(var)?;
                Ok(kir::Type::variable(&*scope, var))
            }
        }
    }
}

/// the constant `c`: it has no name to resolve
fn constant(c: &sir::Constant) -> kir::Constant {
    match c {
        sir::Constant::Bool(b) => kir::Constant::Bool(b.clone()),
        sir::Constant::Number(n) => kir::Constant::Number(n.clone()),
        sir::Constant::Character(c) => kir::Constant::Character(c.clone()),
    }
}
