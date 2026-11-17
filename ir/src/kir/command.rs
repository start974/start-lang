use crate::kir::{ExprId, Node, Scope, TypeId};
use crate::sir;

// ============================================================================
// Command Kind
// ============================================================================

/// what a `Command` is, to match on
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandKind {
    /// the place of the type definition in the order of the commands; the
    /// definition itself is in the `Module`
    DefineType(TypeId),
    /// the place of the expression definition, as `DefineType`
    DefineExpr(ExprId),
    /// the expression to evaluate: a definition of the module, of a fresh
    /// name
    Eval(ExprId),
    /// the expression to type, as `Eval`
    TypeOf(ExprId),
    /// the type definition asked for
    HelpType(Node<TypeId>),
    /// the expression definition asked for
    HelpExpr(Node<ExprId>),
    /// a command the resolution could not build, as lowered: its error is
    /// reported, the passes after it skip it; boxed, rare and larger than
    /// the others
    LeftOut(Box<sir::Command>),
}

// ============================================================================
// Command
// ============================================================================

/// command: built by `eval`, `type_of`, `help_type` or `help_expr`, a
/// `define_type` or `define_expr`, each one checked against its scope (for a
/// define, the module: its own definitions); a definition not placed, an
/// intermediate one, is not shown. No span: what
/// was written is in `pir`, the spans in its nodes
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command(CommandKind);

impl Command {
    /// the place of the type definition `id`; panics if `scope` (the
    /// module) does not have it (a bug of the caller: ids are made by `kir`)
    pub fn define_type<S>(scope: &S, id: TypeId) -> Self
    where
        S: Scope<TypeId>,
    {
        assert!(scope.has(id), "a type of the scope");
        Command(CommandKind::DefineType(id))
    }

    /// the place of the expression definition `id`; panics as `define_type`
    pub fn define_expr<S>(scope: &S, id: ExprId) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(id), "an expression of the scope");
        Command(CommandKind::DefineExpr(id))
    }

    /// `eval` of the expression definition `id`; panics as `define_type`
    pub fn eval<S>(scope: &S, id: ExprId) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(id), "an expression of the scope");
        Command(CommandKind::Eval(id))
    }

    /// `typeof` of the expression definition `id`; panics as `define_type`
    pub fn type_of<S>(scope: &S, id: ExprId) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(id), "an expression of the scope");
        Command(CommandKind::TypeOf(id))
    }

    /// `help var`, of a type definition; panics if `scope` does not have it
    /// (a bug of the caller: ids are made by `kir`)
    pub fn help_type<S>(scope: &S, var: Node<TypeId>) -> Self
    where
        S: Scope<TypeId>,
    {
        assert!(scope.has(var.value), "a type of the scope");
        Command(CommandKind::HelpType(var))
    }

    /// `help var`, of an expression definition; panics as `help_type`
    pub fn help_expr<S>(scope: &S, var: Node<ExprId>) -> Self
    where
        S: Scope<ExprId>,
    {
        assert!(scope.has(var.value), "an expression of the scope");
        Command(CommandKind::HelpExpr(var))
    }

    /// `cmd`, left out: its error reported
    pub fn left_out(cmd: sir::Command) -> Self {
        Command(CommandKind::LeftOut(Box::new(cmd)))
    }

    /// what it is
    pub fn kind(&self) -> &CommandKind {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::{AnyScope, ModuleId};
    use crate::location::Span;

    fn node<T>(value: T) -> Node<T> {
        Node {
            value,
            span: Span::new(5, 6),
        }
    }

    const T: TypeId = TypeId {
        parent: ModuleId(0),
        item: 0,
    };

    const X: ExprId = ExprId {
        parent: ModuleId(0),
        item: 0,
    };

    /// a scope without any definition
    struct Empty;

    impl Scope<ExprId> for Empty {
        fn has(&self, _: ExprId) -> bool {
            false
        }
    }

    impl Scope<TypeId> for Empty {
        fn has(&self, _: TypeId) -> bool {
            false
        }
    }

    /// `Help x.`, lowered
    fn help() -> sir::Command {
        sir::Command::Help(node("x".to_string()))
    }

    #[test]
    fn each_command_built() {
        let cases = [
            (Command::eval(&AnyScope, X), CommandKind::Eval(X)),
            (Command::type_of(&AnyScope, X), CommandKind::TypeOf(X)),
            (
                Command::help_type(&AnyScope, node(T)),
                CommandKind::HelpType(node(T)),
            ),
            (
                Command::help_expr(&AnyScope, node(X)),
                CommandKind::HelpExpr(node(X)),
            ),
            (
                Command::define_type(&AnyScope, T),
                CommandKind::DefineType(T),
            ),
            (
                Command::define_expr(&AnyScope, X),
                CommandKind::DefineExpr(X),
            ),
            (
                Command::left_out(help()),
                CommandKind::LeftOut(Box::new(help())),
            ),
        ];
        for (cmd, kind) in cases {
            assert_eq!(cmd.kind(), &kind);
        }
    }

    #[test]
    #[should_panic(expected = "a type of the scope")]
    fn a_define_of_a_type_outside_its_scope() {
        Command::define_type(&Empty, T);
    }

    #[test]
    #[should_panic(expected = "an expression of the scope")]
    fn a_define_of_an_expression_outside_its_scope() {
        Command::define_expr(&Empty, X);
    }

    #[test]
    #[should_panic(expected = "an expression of the scope")]
    fn an_eval_outside_its_scope() {
        Command::eval(&Empty, X);
    }

    #[test]
    #[should_panic(expected = "an expression of the scope")]
    fn a_type_of_outside_its_scope() {
        Command::type_of(&Empty, X);
    }

    #[test]
    #[should_panic(expected = "a type of the scope")]
    fn a_help_on_a_type_outside_its_scope() {
        Command::help_type(&Empty, node(T));
    }

    #[test]
    #[should_panic(expected = "an expression of the scope")]
    fn a_help_on_an_expression_outside_its_scope() {
        Command::help_expr(&Empty, node(X));
    }
}
