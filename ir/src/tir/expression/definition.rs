use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::tir::ty::definition::help_ty;
use crate::tir::{
    Documentation, Documented, ExprId, Expression, Mismatch, Name, Named, Names, Node, PrettyIn,
    Type, TypeAnnotation, TypeEnv, Typed,
};
use pp::pretty::*;

// ============================================================================
// Expression Definition
// ============================================================================

/// `name : ty := body`, as `kir::ExprDef`, its body always there; its type
/// is the one of `body`, given as `ty` if it is compatible
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprDef {
    id: ExprId,
    /// defined name, written or fresh
    name: Name,
    /// span of the whole definition (`a : nat := 3`)
    span: Span,
    /// empty when there is none
    doc: Documentation,
    /// as given, or the type of `body`
    annotation: TypeAnnotation,
    body: Expression,
}

impl ExprDef {
    /// the definition `id` of `body`, of the type of `body`: a fresh name,
    /// the span of `body`, no documentation
    pub fn new(id: ExprId, body: Expression) -> Self {
        let annotation = Node {
            value: body.ty().clone(),
            span: body.span(),
        };
        ExprDef {
            id,
            name: Name::Fresh,
            span: body.span(),
            doc: Documentation::default(),
            annotation: annotation.into(),
            body,
        }
    }

    /// its type given as `annotation`, unfolded in `env`; refused if its
    /// body is not compatible with it
    pub fn set_ty(
        &mut self,
        annotation: TypeAnnotation,
        env: &impl TypeEnv,
    ) -> Result<(), Mismatch> {
        let expected = env.unfold(&annotation);
        let found = self.body.ty();
        if !env.compatible(&expected, found) {
            return Err(Mismatch {
                expected,
                found: found.clone(),
                span: self.body.span(),
            });
        }
        self.annotation = annotation;
        Ok(())
    }

    /// its type given as `annotation`, as `set_ty`
    pub fn with_ty(
        mut self,
        annotation: TypeAnnotation,
        env: &impl TypeEnv,
    ) -> Result<Self, Mismatch> {
        self.set_ty(annotation, env)?;
        Ok(self)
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

    /// its type as given, or the type of its body
    pub fn annotation(&self) -> &TypeAnnotation {
        &self.annotation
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
                    .append(self.annotation.pretty_in(names, theme))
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

/// the answer of a `Help` on an expression definition: `name : ty`, its
/// type as given, its uses named from `names`; then its documentation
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
            .append(help_ty(self.def.annotation(), self.names, theme).group())
            .append(help_doc(self.def.doc(), theme))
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
