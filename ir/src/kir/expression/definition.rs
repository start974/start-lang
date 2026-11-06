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
    /// none when it has an error (reported): the definition keeps its id, its
    /// uses fail without an error of their own
    body: Option<Expression>,
}

impl ExprDef {
    /// made by its module (`Module::define_expr`), which gives its id:
    /// without documentation, type nor body (an error) until they are given
    pub(in crate::kir) fn new(id: ExprId, name: Node<String>, span: Span) -> Self {
        ExprDef {
            id,
            name,
            span,
            doc: None,
            ty: None,
            body: None,
        }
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
        self.body.as_ref()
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
        let body = match &self.body {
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
// Define Expression
// ============================================================================

/// an expression definition being made, already in its module: its id is
/// known before its body (`Module::define_expr`)
#[derive(Debug)]
pub struct DefineExpr<'m> {
    def: &'m mut ExprDef,
}

impl<'m> DefineExpr<'m> {
    pub(in crate::kir) fn new(def: &'m mut ExprDef) -> Self {
        DefineExpr { def }
    }

    /// its id
    pub fn id(&self) -> ExprId {
        self.def.id
    }

    /// documented by `doc`
    pub fn with_doc(mut self, doc: Documentation) -> Self {
        self.set_doc(doc);
        self
    }

    /// documented by `doc`
    pub fn set_doc(&mut self, doc: Documentation) {
        self.def.doc = Some(doc);
    }

    /// of the type `ty`, written by the user
    pub fn with_ty(mut self, ty: Type) -> Self {
        self.set_ty(ty);
        self
    }

    /// of the type `ty`, written by the user
    pub fn set_ty(&mut self, ty: Type) {
        self.def.ty = Some(ty);
    }

    /// standing for `body`; without it, the definition has an error
    pub fn with_body(mut self, body: Expression) -> Self {
        self.set_body(body);
        self
    }

    /// standing for `body`; without it, the definition has an error
    pub fn set_body(&mut self, body: Expression) {
        self.def.body = Some(body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::BuiltinType;
    use crate::kir::{Command, CommandKind, Constant, ExpressionKind, In, Module};
    use num_bigint::BigUint;

    fn node<T>(value: T, start: usize, end: usize) -> Node<T> {
        Node {
            value,
            span: Span::new(start, end),
        }
    }

    fn three(start: usize, end: usize) -> Expression {
        Expression {
            kind: ExpressionKind::Constant(Constant::Number(node(BigUint::from(3u8), start, end))),
            span: Span::new(start, end),
        }
    }

    #[test]
    fn an_expression_defined_step_by_step() {
        let mut program = Program::default();
        let mut module = Module::new(program.next_id(), "m");
        let doc: Documentation = vec!["d".to_string()].into();
        let mut def = module
            .define_expr(node("a".to_string(), 0, 1), Span::new(0, 12))
            .with_doc(doc.clone())
            .with_ty(Type::Builtin(node(BuiltinType::Nat, 4, 7)));
        // the id is known before the body
        let id = def.id();
        def.set_body(three(11, 12));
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
    fn without_a_body_it_has_an_error() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module
            .define_expr(node("e".to_string(), 0, 1), Span::new(0, 4))
            .id();
        let def = module.expr(id);
        assert_eq!((def.ty(), def.body(), def.doc()), (None, None, None));
    }

    #[test]
    fn set_again_the_last_wins() {
        let mut module = Module::new(ModuleId(0), "m");
        let mut def = module.define_expr(node("a".to_string(), 0, 1), Span::new(0, 1));
        def.set_doc(vec!["x".to_string()].into());
        def.set_ty(Type::Builtin(node(BuiltinType::Bool, 0, 1)));
        let id = def
            .with_doc(vec!["y".to_string()].into())
            .with_body(three(0, 1))
            .id();
        assert_eq!(module.expr(id).doc(), Some(&vec!["y".to_string()].into()));
    }
}
