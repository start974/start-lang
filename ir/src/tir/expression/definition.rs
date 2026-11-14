use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::tir::{
    Documentation, Documented, ExprId, Expression, Name, Named, Names, PrettyIn, Type, Typed,
};
use pp::pretty::*;

// ============================================================================
// Expression Definition
// ============================================================================

/// `name : ty := body`, as `kir::ExprDef`, its body always there; its type
/// is the one of `body`, restricted to the declared one by `type_checking`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprDef {
    id: ExprId,
    /// defined name, written or fresh
    name: Name,
    /// span of the whole definition (`a : nat := 3`)
    span: Span,
    /// empty when there is none
    doc: Documentation,
    body: Expression,
}

impl ExprDef {
    /// the definition `id` of `body`, typed: a fresh name, the span of
    /// `body`, no documentation
    pub fn new(id: ExprId, body: Expression) -> Self {
        ExprDef {
            id,
            name: Name::Fresh,
            span: body.span(),
            doc: Documentation::default(),
            body,
        }
    }

    /// named `name`, replacing its name
    pub fn set_name(&mut self, name: Name) {
        self.name = name;
    }

    /// named `name`, replacing its name
    pub fn with_name(mut self, name: Name) -> Self {
        self.set_name(name);
        self
    }

    /// of the span `span`, replacing its span
    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }

    /// of the span `span`, replacing its span
    pub fn with_span(mut self, span: Span) -> Self {
        self.set_span(span);
        self
    }

    /// its id
    pub fn id(&self) -> ExprId {
        self.id
    }

    /// its name, written or fresh
    pub fn name_node(&self) -> &Name {
        &self.name
    }

    /// its body
    pub fn body(&self) -> &Expression {
        &self.body
    }
}

impl Typed for ExprDef {
    fn ty(&self) -> &Type {
        self.body.ty()
    }
}

/// `name@id : ty := body`
impl PrettyIn for ExprDef {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        theme
            .def_var(&reference(names, self.id))
            .append(
                Doc::line()
                    .append(theme.operator(&":"))
                    .append(Doc::space())
                    .append(self.ty().pretty(theme))
                    .nest(4)
                    .group(),
            )
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(
                Doc::line()
                    .append(self.body.pretty_in(names, theme).group())
                    .nest(2),
            )
    }
}

/// the answer of a `Help`: `name : ty`, then its documentation
impl Pretty for ExprDef {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        theme
            .expr_var(&self.name())
            .append(Doc::space())
            .append(theme.operator(&":"))
            .append(Doc::softline())
            .append(self.ty().pretty(theme).group())
            .append(help_doc(&self.doc, theme))
    }
}

/// the documentation of a definition under the answer of a `Help`
pub(crate) fn help_doc<'a>(doc: &'a Documentation, theme: &Theme) -> Doc<'a> {
    if doc.is_empty() {
        return Doc::nil();
    }
    Doc::hardline().append(doc.pretty(theme)).nest(2)
}

impl Documented for ExprDef {
    fn doc(&self) -> &Documentation {
        &self.doc
    }

    fn set_doc(&mut self, doc: Documentation) {
        self.doc = doc;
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
