use crate::kir::reference;
use crate::kir::ty::definition::help_doc;
use crate::location::{Span, Spanned};
use crate::printer::DocBuilder;
use crate::tir::printer::{Ann, Pretty, definition_variable, doc_of, keyword, operator};
use crate::tir::ty::definition::help_ty;
use crate::tir::{
    Documentation, Documented, ExprId, Expression, Mismatch, Name, Named, Names, Node, Type,
    TypeAnnotation, TypeEnv, Typed,
};
use pretty::RcDoc;

// ============================================================================
// Expression Definition
// ============================================================================

/// `name : ty := body`, as `kir::ExprDef`, its body always there; its type
/// is the one of `body`, given as `ty` if it is compatible
#[derive(Debug, Clone, PartialEq)]
pub struct ExprDef {
    id: ExprId,
    /// defined name, written or fresh, its span the one of the definition
    name: Name,
    /// empty when there is none
    doc: Documentation,
    /// as given, or the type of `body`
    annotation: TypeAnnotation,
    body: Expression,
}

impl ExprDef {
    /// the definition `id`, named `name`, of `body`, of the type of `body`,
    /// no documentation
    pub fn new(id: ExprId, name: Name, body: Expression) -> Self {
        let annotation = Node {
            value: body.ty(),
            span: body.span(),
        };
        ExprDef {
            id,
            name,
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
        if !env.compatible(&expected, &found) {
            return Err(Mismatch {
                expected,
                found,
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
    fn ty(&self) -> Type {
        self.body.ty()
    }
}

/// the answer of a `Help` on an expression definition: `name : ty`, its
/// type as given, its uses named from `names`; then its documentation
pub struct ExprHelp<'a, Program>
where
    Program: ?Sized,
{
    pub def: &'a ExprDef,
    pub names: &'a Program,
}

impl<Program, Builder, Aux> Pretty<Builder, Aux> for ExprHelp<'_, Program>
where
    Program: Names + ?Sized,
    Builder: DocBuilder<Aux, Annot = Ann>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Ann> {
        definition_variable(self.def.name())
            .append(Builder::space())
            .append(operator(":"))
            .append(Builder::softline())
            .append(help_ty(self.def.annotation(), self.names).group())
            .append(help_doc(self.def.doc(), Ann::Documentation))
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

impl Named for ExprDef {
    fn name(&self) -> &str {
        self.name.value()
    }
}

/// the span of its name
impl Spanned for ExprDef {
    fn span(&self) -> Span {
        self.name.span()
    }
}

// ============================================================================
// Printing
// ============================================================================

/// an item: its documentation, `def name@id : ty := body`
impl<'n, Program, Builder> Pretty<Builder, &'n Program> for ExprDef
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program, Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        let names = *b.aux();
        let ty = Builder::line()
            .append(operator(":"))
            .append(Builder::space())
            .append(self.annotation().pretty(b))
            .nest(4)
            .group();
        let line = keyword("def")
            .append(Builder::space())
            .append(
                definition_variable(reference(names, self.id()))
                    .append(ty)
                    .append(Builder::space())
                    .append(operator(":="))
                    .append(
                        Builder::line()
                            .append(self.body().pretty(b).group())
                            .nest(2),
                    ),
            )
            .group();
        doc_of(self)
            .map(|doc| doc.append(Builder::hardline()))
            .unwrap_or_else(Builder::nil)
            .append(line)
    }
}
