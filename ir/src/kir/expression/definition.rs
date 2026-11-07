use crate::kir::{Documentation, Expression, ModuleId, Node, PrettyIn, Program, Type};
use crate::location::{Span, Spanned};
use pp::pretty::*;
use std::fmt;

// ============================================================================
// Expression Identifier
// ============================================================================

/// identifier of an expression definition, given by the resolution: its
/// module (`parent`), and its index among the expression definitions of the
/// module (shown `parent.item`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExprId {
    pub(in crate::kir) parent: ModuleId,
    pub(in crate::kir) item: usize,
}

impl fmt::Display for ExprId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.parent, self.item)
    }
}

// ============================================================================
// Expression Definition
// ============================================================================

/// `name [: ty] := body`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprDef {
    id: ExprId,
    /// defined name and its span
    name: Node<String>,
    /// span of the whole definition (`a : nat := 3`)
    span: Span,
    doc: Option<Documentation>,
    /// the type written by the user (`a : T := …`)
    ty: Option<Type>,
    state: State,
}

/// an expression definition is declared, then defined or left out, once
#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Declared,
    Defined(Expression),
    /// it has an error (reported): the definition keeps its id, its uses
    /// fail without an error of their own
    LeftOut,
}

impl ExprDef {
    /// declared by its store (`ExprStore::declare_expr`), which gives its
    /// id: without documentation, type nor body
    pub(in crate::kir) fn new(id: ExprId, name: Node<String>, span: Span) -> Self {
        ExprDef {
            id,
            name,
            span,
            doc: None,
            ty: None,
            state: State::Declared,
        }
    }

    /// documented by `doc`
    pub(in crate::kir) fn set_doc(&mut self, doc: Documentation) {
        self.doc = Some(doc);
    }

    /// of the type `ty`, written by the user
    pub(in crate::kir) fn set_ty(&mut self, ty: Type) {
        self.ty = Some(ty);
    }

    /// standing for `body`
    pub(in crate::kir) fn define(&mut self, body: Expression) {
        self.finish(State::Defined(body));
    }

    /// left without body
    pub(in crate::kir) fn leave_out(&mut self) {
        self.finish(State::LeftOut);
    }

    fn finish(&mut self, state: State) {
        assert_eq!(self.state, State::Declared, "an expression defined once");
        self.state = state;
    }

    /// neither defined nor left out
    pub(in crate::kir) fn is_pending(&self) -> bool {
        self.state == State::Declared
    }

    /// its id
    pub fn id(&self) -> ExprId {
        self.id
    }

    /// defined name and its span
    pub fn name(&self) -> &Node<String> {
        &self.name
    }

    /// its documentation
    pub fn doc(&self) -> Option<&Documentation> {
        self.doc.as_ref()
    }

    /// the type written by the user
    pub fn ty(&self) -> Option<&Type> {
        self.ty.as_ref()
    }

    /// its body, none when it has an error
    pub fn body(&self) -> Option<&Expression> {
        match &self.state {
            State::Defined(body) => Some(body),
            State::Declared | State::LeftOut => None,
        }
    }
}

/// `name@id [: ty] := body`
impl PrettyIn for ExprDef {
    fn pretty_in<'a>(&'a self, program: &'a Program, theme: &Theme) -> Doc<'a> {
        let ty = match &self.ty {
            Some(ty) => Doc::line()
                .append(theme.operator(&":"))
                .append(Doc::space())
                .append(ty.pretty_in(program, theme))
                .nest(4)
                .group(),
            None => Doc::nil(),
        };
        let body = match self.body() {
            Some(body) => body.pretty_in(program, theme).group(),
            None => Doc::nil(),
        };
        theme
            .def_var(&program.reference(self.id))
            .append(ty)
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(Doc::line().append(body).nest(2))
    }
}

impl Spanned for ExprDef {
    fn span(&self) -> Span {
        self.span
    }
}

// ============================================================================
// Expression Store
// ============================================================================

/// where the expression definitions are made, as `TypeStore`: declared (its
/// id, its name), then defined by its body or left out (an error), once;
/// between the calls, the store is free
pub trait ExprStore {
    /// declare the expression definition `name`, after the others; `span` is
    /// the whole definition. Its id is valid at once, its body comes after
    fn declare_expr(&mut self, name: Node<String>, span: Span) -> ExprId;

    /// the declared expression definition `id` documented by `doc`
    fn document_expr(&mut self, id: ExprId, doc: Documentation);

    /// the declared expression definition `id` of the type `ty`, written by
    /// the user
    fn type_expr(&mut self, id: ExprId, ty: Type);

    /// the declared expression definition `id` stands for `body`; panics if
    /// it is already defined or left out
    fn define_expr(&mut self, id: ExprId, body: Expression);

    /// the declared expression definition `id` left without body: it has an
    /// error (reported), its uses fail without an error of their own; panics
    /// if it is already defined or left out
    fn leave_out_expr(&mut self, id: ExprId);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::BuiltinType;
    use crate::kir::{AnyScope, Command, CommandKind, Constant, ExprStore, In, Module};
    use num_bigint::BigUint;

    fn node<T>(value: T, start: usize, end: usize) -> Node<T> {
        Node {
            value,
            span: Span::new(start, end),
        }
    }

    fn three(start: usize, end: usize) -> Expression {
        Expression::constant(Constant::Number(node(BigUint::from(3u8), start, end)))
    }

    #[test]
    fn an_expression_declared_then_defined() {
        let mut program = Program::default();
        let mut module = Module::new(program.next_id(), "m");
        let doc: Documentation = vec!["d".to_string()].into();
        let id = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 12));
        // declared: its id is valid, it has no body yet
        assert_eq!(module.expr(id).body(), None);
        module.document_expr(id, doc.clone());
        module.type_expr(id, Type::builtin(node(BuiltinType::Nat, 4, 7)));
        module.define_expr(id, three(11, 12));
        module.command(Command {
            kind: CommandKind::Define(id.into()),
            span: Span::new(0, 13),
        });
        program.add(module);

        let a = program.expr(id);
        assert_eq!((a.id(), id.to_string()), (id, "0.0".to_string()));
        assert_eq!(a.name().value, "a");
        assert_eq!((a.doc(), a.span()), (Some(&doc), Span::new(0, 12)));
        assert_eq!(a.body(), Some(&three(11, 12)));
        let shown = In {
            value: program.module(id.parent),
            program: &program,
        };
        assert_eq!(
            shown.make_string(&Theme::default()),
            "(** d *)\nDefinition a@0.0 : nat := 3."
        );
    }

    #[test]
    fn left_out_it_has_an_error() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module.declare_expr(node("e".to_string(), 0, 1), Span::new(0, 4));
        module.leave_out_expr(id);
        let def = module.expr(id);
        assert_eq!(
            (def.ty(), def.body(), def.doc(), def.is_pending()),
            (None, None, None, false)
        );
    }

    #[test]
    fn documented_again_the_last_wins() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 1));
        module.document_expr(id, vec!["x".to_string()].into());
        module.document_expr(id, vec!["y".to_string()].into());
        assert_eq!(module.expr(id).doc(), Some(&vec!["y".to_string()].into()));
    }

    #[test]
    #[should_panic(expected = "an expression defined once")]
    fn defined_twice() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 1));
        module.define_expr(id, three(0, 1));
        module.define_expr(id, three(0, 1));
    }

    #[test]
    #[should_panic(expected = "an expression defined once")]
    fn defined_after_left_out() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 1));
        module.leave_out_expr(id);
        module.define_expr(id, three(0, 1));
    }

    #[test]
    fn its_id_used_in_a_later_definition() {
        let mut program = Program::default();
        let mut module = Module::new(program.next_id(), "m");
        let a = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 6));
        module.define_expr(a, three(5, 6));
        let b = module.declare_expr(node("b".to_string(), 7, 8), Span::new(7, 13));
        module.define_expr(b, Expression::variable(&AnyScope, node(a, 12, 13)));
        program.add(module);
        let shown = In {
            value: program.expr(b),
            program: &program,
        };
        assert_eq!(shown.make_string(&Theme::default()), "b@0.1 :=\n  a@0.0");
    }
}
