//! The resolver of a file: its module declared, then each command resolved
//! against the names in scope and placed in the module, by the mode `M`
//! (`Declare`, `Resolve`). Every step is a `Result`, with the errors of
//! every part (`combine`); a definition with errors keeps its place and what
//! was resolved of it.

use super::error::{self, Expected};
use super::scope::Scope;
use super::{Declare, Ordered, Resolve, Result};
use errors::all;
use errors::{Message, ResultErrors as _};
use ir::kir::{DocumentedStore as _, ExprStore as _, TypeStore as _};
use ir::location::Spanned as _;
use ir::{kir, sir};

// ============================================================================
// Resolver
// ============================================================================

/// the resolution of one file by the mode `M` (`Ordered`, or `Forward`),
/// its module importing the modules resolved before
/// (`Resolving::resolve`)
#[derive(Debug)]
pub struct Resolution<'a, M = Ordered> {
    /// the modules resolved before, imported
    previous: &'a [kir::Module],
    /// the module of the file, being built
    pub(super) module: kir::Module,
    /// the names in scope at this point
    scope: Scope,
    /// the state of the mode on the file, made by `Declare::declare_module`
    mode: M,
}

impl<'a, M> Resolution<'a, M>
where
    M: Declare + Resolve,
{
    /// the module of `file` declared after the `previous` ones, their names
    /// in scope, then what the mode declares before the commands
    pub(super) fn new(previous: &'a [kir::Module], file: &sir::File) -> Self {
        let mut resolution = Self {
            previous,
            module: declare_module(kir::ModuleId(previous.len()), file),
            scope: Scope::of(previous),
            mode: M::default(),
        };
        let Self {
            module,
            scope,
            mode,
            ..
        } = &mut resolution;
        mode.declare_module(module, scope, file);
        resolution
    }

    /// each command of `file` resolved, then the module defined, only
    /// without error; or the errors of every command
    pub(super) fn resolve(&mut self, file: &sir::File) -> Result<()> {
        all::<_, ()>(file.commands.iter().map(|cmd| self.command(cmd)))?;
        self.module.define();
        Ok(())
    }

    /// resolve `cmd`: its definition declared (`Declare`), then defined;
    /// each error with what is done with the command
    fn command(&mut self, cmd: &sir::Command) -> Result<()> {
        let recovery = Message::text(recovery(&cmd.kind));
        let module = &mut self.module;
        // a definition declared with an error (a name defined twice) is not
        // resolved: it stays declared, its module is not defined
        match &cmd.kind {
            // a definition keeps its place even with errors
            sir::CommandKind::ExpressionDefinition(def) => {
                self.mode.declare_expr(module, def).and_then(|id| {
                    self.place(kir::Command::define_expr(&self.module, id));
                    self.define_expr(def, id)
                })
            }
            sir::CommandKind::TypeDefinition(def) => {
                self.mode.declare_type(module, def).and_then(|id| {
                    self.place(kir::Command::define_type(&self.module, id));
                    self.define_type(def, id)
                })
            }
            sir::CommandKind::Eval(expr) => self.eval(expr).map(|cmd| self.place(cmd)),
            sir::CommandKind::TypeOf(expr) => self.type_of(expr).map(|cmd| self.place(cmd)),
            sir::CommandKind::Help(var) => self.help(var).map(|cmd| self.place(cmd)),
        }
        .map_err(|errors| {
            errors
                .into_iter()
                .map(|err| err.with_recovery(recovery.clone()))
                .collect()
        })
    }

    /// resolve `def`, then define the expression definition `id`: typed if its type is written and resolved;
    /// left out, without body, if its body is not resolved: its uses are not
    /// reported again; then `Resolve::defined_expr`
    fn define_expr(&mut self, def: &sir::ExpressionDefinition, id: kir::ExprId) -> Result<()> {
        let ty = def.ty.as_ref().map(|ty| self.ty(ty)).transpose();
        let body = self.expression(&def.body);
        // the module is built once the resolution, which reads it, is done
        let module = &mut self.module;
        let typed = ty.map(|ty| {
            if let Some(ty) = ty {
                module.type_expr(id, ty);
            }
        });
        let defined = body
            .map(|body| module.define_expr(id, body))
            .inspect_err(|_| module.leave_out_expr(id));
        let sir::Pattern::Variable(name) = &def.pattern;
        M::defined_expr(&mut self.scope, &name.value, id);
        // the body is kept even if only its type fails
        defined.combine(typed).map(|_| ())
    }

    /// as `define_expr`, for a type
    fn define_type(&mut self, def: &sir::TypeDefinition, id: kir::TypeId) -> Result<()> {
        let ty = self.ty(&def.ty);
        let module = &mut self.module;
        let defined = ty
            .map(|ty| module.define_type(id, ty))
            .inspect_err(|_| module.leave_out_type(id));
        M::defined_type(&mut self.scope, &def.name.value, id);
        defined
    }

    /// `eval expr`, or the errors of `expr`
    fn eval(&self, expr: &sir::Expression) -> Result<kir::Command> {
        self.expression(expr).map(kir::Command::eval)
    }

    /// `typeof expr`, or the errors of `expr`
    fn type_of(&self, expr: &sir::Expression) -> Result<kir::Command> {
        self.expression(expr).map(kir::Command::type_of)
    }

    /// `help var`: an expression, or else a type
    fn help(&self, var: &sir::Node<String>) -> Result<kir::Command> {
        let command = match (self.scope.expr(var), self.scope.ty(var)) {
            (Ok(expr), _) => kir::Command::help_expr(self, expr),
            (_, Ok(ty)) => kir::Command::help_type(self, ty),
            (Err(_), Err(_)) => {
                let name = &var.value;
                return Err(error::variable_not_found(name, Expected::Any, var.span()).into());
            }
        };
        Ok(command)
    }

    /// add `command` to the module
    fn place(&mut self, command: kir::Command) {
        self.module.command(command);
    }

    /// the type `ty`, its names resolved
    fn ty(&self, ty: &sir::Type) -> Result<kir::Type> {
        match ty {
            sir::Type::Builtin(b) => Ok(kir::Type::builtin(b.clone())),
            sir::Type::Variable(var) => {
                let var = self.scope.ty(var)?;
                Ok(kir::Type::variable(self, var))
            }
        }
    }

    /// the expression `expr`, its names resolved
    fn expression(&self, expr: &sir::Expression) -> Result<kir::Expression> {
        match &expr.kind {
            sir::ExpressionKind::Variable(var) => {
                let var = self.scope.expr(var)?;
                Ok(kir::Expression::variable(self, var))
            }
            sir::ExpressionKind::Constant(c) => Ok(kir::Expression::constant(constant(c))),
            sir::ExpressionKind::Typed { expr, ty } => self.typed(expr, ty),
        }
    }

    /// the expression `expr: ty`, its names resolved; the errors of both
    fn typed(&self, expr: &sir::Expression, ty: &sir::Type) -> Result<kir::Expression> {
        let (expr, ty) = self.expression(expr).combine(self.ty(ty))?;
        Ok(kir::Expression::typed(expr, ty))
    }
}

/// the expression definitions of the module and of the previous ones
impl<M> kir::Scope<kir::ExprId> for Resolution<'_, M> {
    fn has(&self, id: kir::ExprId) -> bool {
        self.module.has(id) || self.previous.iter().any(|m| m.has(id))
    }
}

/// as for the expressions, the type definitions
impl<M> kir::Scope<kir::TypeId> for Resolution<'_, M> {
    fn has(&self, id: kir::TypeId) -> bool {
        self.module.has(id) || self.previous.iter().any(|m| m.has(id))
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
// Declaration
// ============================================================================

/// the module `id` of `file`, with its documentation
fn declare_module(id: kir::ModuleId, file: &sir::File) -> kir::Module {
    let module = kir::Module::new(id, file.source.clone());
    match &file.module_doc {
        Some(doc) => module.with_doc_of(id, doc.clone()),
        None => module,
    }
}

/// declare the expression definition `def` in `module`, with its
/// documentation; its name is not in scope yet
pub(super) fn declare_expr(
    module: &mut kir::Module,
    def: &sir::ExpressionDefinition,
) -> kir::ExprId {
    let sir::Pattern::Variable(name) = &def.pattern;
    let id = module.declare_expr(name.clone(), def.span());
    if let Some(doc) = &def.doc {
        module.set_doc_of(id, doc.clone());
    }
    id
}

/// as `declare_expr`, for a type
pub(super) fn declare_type(module: &mut kir::Module, def: &sir::TypeDefinition) -> kir::TypeId {
    let id = module.declare_type(def.name.clone(), def.span());
    if let Some(doc) = &def.doc {
        module.set_doc_of(id, doc.clone());
    }
    id
}
