//! `ResolveForward` and `ResolveShadowed` on the nodes of the sir. A file
//! declares its definitions itself; their bodies and the expressions of the
//! commands are resolved in `ResolveShadowed`. Every step gives a `Partial`,
//! with the errors of every part: a name that resolves to nothing is an
//! error node in its place, the rest is kept.

use super::env::Env;
use super::error::{self, Expected, LEFT_OUT_COMMAND, LEFT_OUT_DEF, REPLACED};
use super::{Resolve, ResolveForward, ResolveShadowed, Result};
use errors::{Errors, Message, Partial, Transpose as _};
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

/// a new module, built in `env`: its last one, taken out and defined, with
/// the errors of its commands
impl Resolve<kir::Module> for sir::File {
    type Defined = ();

    fn open(&self, env: &mut Env) {
        let id = kir::ModuleId(env.count());
        let module = kir::Module::new(id, self.source.clone());
        env.modules().push(match &self.module_doc {
            Some(doc) => module.with_doc_of(id, doc.clone()),
            None => module,
        });
    }

    fn close(&self, env: &mut Env, defined: Partial<()>) -> Partial<kir::Module> {
        defined.and_then(|()| {
            // only `Forward` makes one: in source order, a use is of a previous definition
            // shortcut: the cycle is not cut, until a pass follows `order`
            let cycle =
                (env.module().order().err()).map(|cycle| error::cycle(env.module(), &cycle));
            let mut module = env.modules().pop().expect("the module of the file");
            module.define();
            Partial::ok(module).with_errors(cycle)
        })
    }
}

/// every definition of the file declared in the module, its name in scope
/// now, or an error if it is already defined in the file; then each command
/// defined, in order; a definition declared with an error is left out:
/// without body, its name not in scope
impl ResolveForward<kir::Module> for sir::File {
    type Declared = Vec<Partial<Declared>>;

    fn declare(&self, env: &mut Env) -> Partial<Self::Declared> {
        let declared = self.commands.iter().map(|cmd| match &cmd.kind {
            sir::CommandKind::ExpressionDefinition(def) => {
                let sir::Pattern::Variable(name) = &def.pattern;
                let id = declare_expr(def, env);
                let once = env.once(name);
                if once.is_ok() {
                    env.set_expr(&name.value, id);
                }
                declared(Declared::Expr(id), once)
            }
            sir::CommandKind::TypeDefinition(def) => {
                let id = declare_type(def, env);
                let once = env.once(&def.name);
                if once.is_ok() {
                    env.set_type(&def.name.value, id);
                }
                declared(Declared::Type(id), once)
            }
            sir::CommandKind::Eval(_) | sir::CommandKind::TypeOf(_) | sir::CommandKind::Help(_) => {
                Partial::ok(Declared::Nothing)
            }
        });
        Partial::ok(declared.collect())
    }

    fn define(&self, env: &mut Env, declared: Self::Declared) -> Partial<()> {
        (self.commands.iter().zip(declared))
            .map(|(cmd, declared)| {
                if !declared.is_ok() {
                    let module = env.module();
                    match declared.value {
                        Declared::Expr(id) => module.leave_out_expr(id),
                        Declared::Type(id) => module.leave_out_type(id),
                        Declared::Nothing => {}
                    }
                    module.command(kir::Command::left_out(cmd.clone()));
                    return Partial::ok(()).with_errors(recovered(declared.errors, LEFT_OUT_DEF));
                }
                match (&cmd.kind, declared.value) {
                    (sir::CommandKind::ExpressionDefinition(def), Declared::Expr(id)) => {
                        define_expr(def, env, id)
                    }
                    (sir::CommandKind::TypeDefinition(def), Declared::Type(id)) => {
                        define_type(def, env, id)
                    }
                    _ => command(cmd, env),
                }
            })
            .collect()
    }
}

/// `what`, declared, with the error of `once` if its name is already defined
fn declared(what: Declared, once: Result<()>) -> Partial<Declared> {
    Partial::ok(what).with_errors(once.err().into_iter().flatten())
}

/// each command in order: a definition declared, defined, then its name in
/// env, even with errors
impl ResolveShadowed<kir::Module> for sir::File {
    fn define_shadowed(&self, env: &mut Env) -> Partial<()> {
        (self.commands.iter())
            .map(|cmd| match &cmd.kind {
                sir::CommandKind::ExpressionDefinition(def) => {
                    let sir::Pattern::Variable(name) = &def.pattern;
                    let id = declare_expr(def, env);
                    let defined = define_expr(def, env, id);
                    env.set_expr(&name.value, id);
                    defined
                }
                sir::CommandKind::TypeDefinition(def) => {
                    let id = declare_type(def, env);
                    let defined = define_type(def, env, id);
                    env.set_type(&def.name.value, id);
                    defined
                }
                _ => command(cmd, env),
            })
            .collect()
    }
}

/// `errors`, each one with `recovery`: what is done with it
fn recovered(errors: Errors, recovery: &str) -> Errors {
    (errors.into_iter())
        .map(|err| err.with_recovery(Message::text(recovery)))
        .collect()
}

// ============================================================================
// Commands
// ============================================================================

/// a command that defines nothing, its expression resolved, placed in the
/// module; a `help` of no definition is left out
fn command(cmd: &sir::Command, env: &mut Env) -> Partial<()> {
    let command = match &cmd.kind {
        sir::CommandKind::Eval(expr) => fresh(expr, env).map(|id| kir::Command::eval(&*env, id)),
        sir::CommandKind::TypeOf(expr) => {
            fresh(expr, env).map(|id| kir::Command::type_of(&*env, id))
        }
        sir::CommandKind::Help(var) => match help(var, env) {
            Ok(help) => Partial::ok(help),
            Err(errors) => Partial::ok(kir::Command::left_out(cmd.clone()))
                .with_errors(recovered(errors, LEFT_OUT_COMMAND)),
        },
        sir::CommandKind::ExpressionDefinition(_) | sir::CommandKind::TypeDefinition(_) => {
            unreachable!("a definition declared as its kind")
        }
    };
    command.map(|command| env.module().command(command))
}

/// `expr` resolved, the body of a new definition of the module, of a fresh
/// name
fn fresh(expr: &sir::Expression, env: &mut Env) -> Partial<kir::ExprId> {
    expr.resolve_shadowed(env).map(|body| {
        let module = env.module();
        let id = module.declare_expr(kir::Name::Fresh, expr.span());
        module.define_expr(id, body);
        id
    })
}

/// `help var`: an expression, or else a type
fn help(var: &sir::Node<String>, env: &Env) -> Result<kir::Command> {
    match (env.expr(var), env.ty(var)) {
        (Ok(expr), _) => Ok(kir::Command::help_expr(env, expr)),
        (_, Ok(ty)) => Ok(kir::Command::help_type(env, ty)),
        (Err(_), Err(_)) => {
            Err(error::variable_not_found(&var.value, Expected::Any, var.span()).into())
        }
    }
}

// ============================================================================
// Definitions
// ============================================================================

/// `def` declared in the module being built, with its documentation
fn declare_expr(def: &sir::ExpressionDefinition, env: &mut Env) -> kir::ExprId {
    let sir::Pattern::Variable(name) = &def.pattern;
    let module = env.module();
    let id = module.declare_expr(name.clone(), def.span());
    if let Some(doc) = &def.doc {
        module.set_doc_of(id, doc.clone());
    }
    id
}

/// `def`, declared as `id`, placed in the commands, typed if its type is
/// written, defined by its body
fn define_expr(def: &sir::ExpressionDefinition, env: &mut Env, id: kir::ExprId) -> Partial<()> {
    let command = kir::Command::define_expr(&*env, id);
    env.module().command(command);
    let ty = (def.ty.as_ref())
        .map(|ty| ty.resolve_shadowed(env))
        .transpose();
    let body = def.body.resolve_shadowed(env);
    ty.zip(body).map(|(ty, body)| {
        let module = env.module();
        if let Some(ty) = ty {
            module.type_expr(id, ty);
        }
        module.define_expr(id, body);
    })
}

/// as `declare_expr`, for a type
fn declare_type(def: &sir::TypeDefinition, env: &mut Env) -> kir::TypeId {
    let module = env.module();
    let id = module.declare_type(def.name.clone(), def.span());
    if let Some(doc) = &def.doc {
        module.set_doc_of(id, doc.clone());
    }
    id
}

/// as `define_expr`, for a type
fn define_type(def: &sir::TypeDefinition, env: &mut Env, id: kir::TypeId) -> Partial<()> {
    let command = kir::Command::define_type(&*env, id);
    env.module().command(command);
    (def.ty.resolve_shadowed(env)).map(|ty| env.module().define_type(id, ty))
}

// ============================================================================
// Expressions and types
// ============================================================================

/// nothing around an expression: it gives itself
impl Resolve<kir::Expression> for sir::Expression {
    type Defined = kir::Expression;

    fn open(&self, _: &mut Env) {}

    fn close(&self, _: &mut Env, defined: Partial<kir::Expression>) -> Partial<kir::Expression> {
        defined
    }
}

/// the expression, its names resolved: it defines none
impl ResolveShadowed<kir::Expression> for sir::Expression {
    fn define_shadowed(&self, env: &mut Env) -> Partial<kir::Expression> {
        match &self.kind {
            sir::ExpressionKind::Variable(name) => match env.expr(name) {
                Ok(var) => Partial::ok(kir::Expression::variable(&*env, var)),
                Err(errors) => Partial::ok(kir::Expression::error(name.span()))
                    .with_errors(recovered(errors, REPLACED)),
            },
            sir::ExpressionKind::Constant(c) => Partial::ok(kir::Expression::constant(constant(c))),
            // the errors of both
            sir::ExpressionKind::Typed { expr, ty } => (expr.resolve_shadowed(env))
                .zip(ty.resolve_shadowed(env))
                .map(|(expr, ty)| kir::Expression::typed(expr, ty)),
        }
    }
}

/// as for an expression, nothing around a type
impl Resolve<kir::Type> for sir::Type {
    type Defined = kir::Type;

    fn open(&self, _: &mut Env) {}

    fn close(&self, _: &mut Env, defined: Partial<kir::Type>) -> Partial<kir::Type> {
        defined
    }
}

/// the type, its names resolved
impl ResolveShadowed<kir::Type> for sir::Type {
    fn define_shadowed(&self, env: &mut Env) -> Partial<kir::Type> {
        match self {
            sir::Type::Builtin(b) => Partial::ok(kir::Type::builtin(b.clone())),
            sir::Type::Variable(name) => match env.ty(name) {
                Ok(var) => Partial::ok(kir::Type::variable(&*env, var)),
                Err(errors) => Partial::ok(kir::Type::error(name.span()))
                    .with_errors(recovered(errors, REPLACED)),
            },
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
