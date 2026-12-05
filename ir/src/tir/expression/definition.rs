//! The definition of an expression: its name, its documentation, its type and its body.

use crate::kir::reference;
use crate::location::{Span, Spanned};
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateDecimal, AnnotateDefinitionVariable,
    AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword, AnnotateNumber,
    AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::tir::printer::{Pretty, doc_of};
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
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let name = reference(*b.aux(), self.id());
        let doc = doc_of(b, self)
            .map(|doc| doc.append(Builder::hardline()))
            .unwrap_or_else(Builder::nil);
        let ty = Builder::line()
            .append(RcDoc::text(":").annotate_symbol())
            .append(Builder::space())
            .append(self.annotation().pretty(b))
            .nest(4)
            .group();
        let body = Builder::line()
            .append(self.body().pretty(b).group())
            .nest(2);
        let content = RcDoc::text(name)
            .annotate_definition_variable()
            .append(ty)
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_symbol())
            .append(body);
        let definition = RcDoc::text("def")
            .annotate_keyword()
            .append(Builder::space())
            .append(content)
            .group();
        doc.append(definition)
    }
}
