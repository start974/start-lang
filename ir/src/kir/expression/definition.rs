use crate::kir::ty::definition::{help_doc, help_ty};
use crate::kir::{
    Documentation, Documented, Expression, ModuleId, Named, Names, Node, PrettyIn, State, Type,
    reference,
};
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
    pub(crate) parent: ModuleId,
    pub(crate) item: usize,
}

impl ExprId {
    /// the module of the definition
    pub fn parent(&self) -> ModuleId {
        self.parent
    }
}

impl fmt::Display for ExprId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.parent, self.item)
    }
}

// ============================================================================
// Name
// ============================================================================

/// name of an expression definition: written in the source, or fresh, made
/// by the resolution for an expression without name (the one of an `Eval`,
/// a `TypeOf`); a fresh name is never in scope
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Name {
    Source(Node<String>),
    /// shown `_`
    Fresh,
}

impl Name {
    /// the name, `_` when fresh
    pub fn value(&self) -> &str {
        match self {
            Name::Source(name) => &name.value,
            Name::Fresh => "_",
        }
    }
}

impl From<Node<String>> for Name {
    fn from(name: Node<String>) -> Self {
        Name::Source(name)
    }
}

// ============================================================================
// Expression Definition
// ============================================================================

/// `name [: ty] := body`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprDef {
    id: ExprId,
    /// defined name
    name: Name,
    /// span of the whole definition (`a : nat := 3`)
    span: Span,
    /// empty when there is none
    doc: Documentation,
    /// the type written by the user (`a : T := …`)
    ty: Option<Type>,
    /// declared, then defined or left out
    pub(in crate::kir) state: State<Expression>,
}

impl ExprDef {
    /// declared by its store (`ExprStore::declare_expr`), which gives its
    /// id: without documentation, type nor body
    pub(in crate::kir) fn new(id: ExprId, name: Name, span: Span) -> Self {
        ExprDef {
            id,
            name,
            span,
            doc: Documentation::default(),
            ty: None,
            state: State::Declared,
        }
    }

    /// of the type `ty`, written by the user
    pub(in crate::kir) fn set_ty(&mut self, ty: Type) {
        self.ty = Some(ty);
    }

    /// its id
    pub fn id(&self) -> ExprId {
        self.id
    }

    /// its name, written or fresh
    pub fn name_node(&self) -> &Name {
        &self.name
    }

    /// the span of its name; of the whole definition for a fresh name
    pub fn name_span(&self) -> Span {
        match &self.name {
            Name::Source(name) => name.span,
            Name::Fresh => self.span,
        }
    }

    /// the type written by the user
    pub fn ty(&self) -> Option<&Type> {
        self.ty.as_ref()
    }

    /// its body, none when it has an error
    pub fn body(&self) -> Option<&Expression> {
        self.state.get()
    }
}

/// `name@id [: ty] := body`
impl PrettyIn for ExprDef {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        let ty = match &self.ty {
            Some(ty) => Doc::line()
                .append(theme.operator(&":"))
                .append(Doc::space())
                .append(ty.pretty_in(names, theme))
                .nest(4)
                .group(),
            None => Doc::nil(),
        };
        let body = match self.body() {
            Some(body) => body.pretty_in(names, theme).group(),
            None => Doc::nil(),
        };
        theme
            .def_var(&reference(names, self.id))
            .append(ty)
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(Doc::line().append(body).nest(2))
    }
}

impl Documented for ExprDef {
    fn doc(&self) -> &Documentation {
        &self.doc
    }

    fn set_doc(&mut self, doc: Documentation) {
        self.doc = doc;
    }
}

/// the answer of a `Help` on an expression definition: `name : ty`, its
/// type as written or inferred, its uses named from `names`; then its
/// documentation
pub struct ExprHelp<'a> {
    pub def: &'a ExprDef,
    pub names: &'a dyn Names,
}

impl Pretty for ExprHelp<'_> {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        theme
            .expr_var(&self.def.name())
            .append(Doc::space())
            .append(theme.operator(&":"))
            .append(Doc::softline())
            .append(help_ty(self.def.ty(), self.names, theme).group())
            .append(help_doc(self.def.doc(), theme))
    }
}

impl Named for ExprDef {
    fn name(&self) -> &str {
        self.name.value()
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
/// between the calls, the store is free; documented by `Documented`
pub trait ExprStore {
    /// declare the expression definition `name`, after the others; `span` is the whole
    /// definition. Its id is valid at once, its body comes after
    fn declare_expr(&mut self, name: impl Into<Name>, span: Span) -> ExprId;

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
    use crate::kir::{AnyScope, Command, Constant, DocumentedStore, ExprStore, In, Module};
    use crate::location::SourceId;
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
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let doc: Documentation = vec!["d".to_string()].into();
        let id = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 12));
        // declared: its id is valid, it has no body yet
        assert_eq!(module[id].body(), None);
        module.set_doc_of(id, doc.clone());
        module.type_expr(id, Type::builtin(node(BuiltinType::Nat, 4, 7)));
        module.define_expr(id, three(11, 12));
        module.command(Command::define_expr(&module, id));
        module.define();

        let a = &module[id];
        assert_eq!((a.id(), id.to_string()), (id, "0.0".to_string()));
        assert_eq!(a.name(), "a");
        assert_eq!((a.doc(), a.span()), (&doc, Span::new(0, 12)));
        assert_eq!(a.body(), Some(&three(11, 12)));
        let shown = In {
            value: &module,
            names: &module,
        };
        assert_eq!(
            shown.make_string(&Theme::default()),
            "(** d *)\nDefinition a@0.0 : nat := 3."
        );
    }

    #[test]
    fn left_out_it_has_an_error() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_expr(node("e".to_string(), 0, 1), Span::new(0, 4));
        module.leave_out_expr(id);
        let def = &module[id];
        assert_eq!(
            (
                def.ty(),
                def.body(),
                def.doc().is_empty(),
                def.state.is_pending()
            ),
            (None, None, true, false)
        );
    }

    #[test]
    fn documented_again_the_last_wins() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 1));
        module.set_doc_of(id, vec!["x".to_string()].into());
        module.set_doc_of(id, vec!["y".to_string()].into());
        assert_eq!(module[id].doc(), &vec!["y".to_string()].into());
    }

    #[test]
    #[should_panic(expected = "a definition defined once")]
    fn defined_twice() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 1));
        module.define_expr(id, three(0, 1));
        module.define_expr(id, three(0, 1));
    }

    #[test]
    #[should_panic(expected = "a definition defined once")]
    fn defined_after_left_out() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let id = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 1));
        module.leave_out_expr(id);
        module.define_expr(id, three(0, 1));
    }

    #[test]
    fn its_id_used_in_a_later_definition() {
        let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
        let a = module.declare_expr(node("a".to_string(), 0, 1), Span::new(0, 6));
        module.define_expr(a, three(5, 6));
        let b = module.declare_expr(node("b".to_string(), 7, 8), Span::new(7, 13));
        module.define_expr(b, Expression::variable(&AnyScope, node(a, 12, 13)));
        module.define();
        let shown = In {
            value: &module[b],
            names: &module,
        };
        assert_eq!(shown.make_string(&Theme::default()), "b@0.1 :=\n  a@0.0");
    }
}
