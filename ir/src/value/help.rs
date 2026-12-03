//! The answer of a `Help` on a definition, a result as a value is: its name,
//! its type (a use of a type named, without its id), then its documentation,
//! a line of the markdown on a line of its own. Made from a definition of
//! `kir` or of `tir`.

use crate::builtin::Type as BuiltinType;
use crate::kir;
use crate::kir::{Documentation, Documented, Named, NamedStore, Names, TypeId};
use crate::printer::{
    AnnotateDefinitionVariable, AnnotateDocumentation, AnnotateOperator, AnnotateTypeBuiltin,
    AnnotateTypeVariable, DocBuilder, Pretty,
};
use crate::tir;
use pretty::RcDoc;

// ============================================================================
// Type
// ============================================================================

/// the type of a definition in the answer: a use of a type is named from the
/// names of the program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelpType {
    Builtin(BuiltinType),
    Variable(String),
    /// a type in error
    Error,
}

impl HelpType {
    /// the type `ty` of `kir`, its uses named from `names`
    fn from_kir<Program>(ty: &kir::Type, names: &Program) -> Self
    where
        Program: Names + ?Sized,
    {
        match ty {
            kir::Type::Builtin(builtin) => HelpType::Builtin(builtin.value),
            kir::Type::Variable(var) => {
                HelpType::Variable(NamedStore::<TypeId>::name_of(names, var.value).to_string())
            }
            kir::Type::Error(_) => HelpType::Error,
        }
    }

    /// the type `ty` of `tir`, as given, its uses named from `names`
    fn from_tir<Program>(ty: &tir::TypeAnnotation, names: &Program) -> Self
    where
        Program: Names + ?Sized,
    {
        match ty {
            tir::TypeAnnotation::Builtin(builtin) => HelpType::Builtin(builtin.value),
            tir::TypeAnnotation::Variable(var) => {
                HelpType::Variable(NamedStore::<TypeId>::name_of(names, var.value).to_string())
            }
        }
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for HelpType
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>:
        AnnotateTypeBuiltin<'x, Builder::Annot> + AnnotateTypeVariable<'x, Builder::Annot>,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Builder::Annot> {
        match self {
            HelpType::Builtin(builtin) => {
                RcDoc::text(builtin.source_name()).annotate_type_builtin()
            }
            HelpType::Variable(name) => RcDoc::text(name.as_str()).annotate_type_variable(),
            HelpType::Error => RcDoc::text("<error>"),
        }
    }
}

// ============================================================================
// Type Help
// ============================================================================

/// the answer of a `Help` on a type definition: `name := ty`, then its
/// documentation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeHelp {
    pub name: String,
    pub ty: HelpType,
    pub doc: Documentation,
}

impl TypeHelp {
    /// the answer for `def` of `kir`, its uses of a type named from `names`
    pub fn from_kir<Program>(def: &kir::TypeDef, names: &Program) -> Self
    where
        Program: Names + ?Sized,
    {
        TypeHelp {
            name: def.name().to_string(),
            ty: HelpType::from_kir(def.ty(), names),
            doc: def.doc().clone(),
        }
    }

    /// the answer for `def` of `tir`, its type as given
    pub fn from_tir<Program>(def: &tir::TypeDef, names: &Program) -> Self
    where
        Program: Names + ?Sized,
    {
        TypeHelp {
            name: def.name().to_string(),
            ty: HelpType::from_tir(def.ty(), names),
            doc: def.doc().clone(),
        }
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for TypeHelp
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self.name.as_str())
            .annotate_definition_variable()
            .append(Builder::space())
            .append(RcDoc::text(":=").annotate_operator())
            .append(Builder::softline())
            .append(self.ty.pretty(b).group())
            .append(help_doc(&self.doc))
    }
}

// ============================================================================
// Expression Help
// ============================================================================

/// the answer of a `Help` on an expression definition: `name : ty`, then its
/// documentation; no type if a definition of `kir` has none written (an
/// incomplete one: its errors are reported, not its type)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprHelp {
    pub name: String,
    pub ty: Option<HelpType>,
    pub doc: Documentation,
}

impl ExprHelp {
    /// the answer for `def` of `kir`, its type as written
    pub fn from_kir<Program>(def: &kir::ExprDef, names: &Program) -> Self
    where
        Program: Names + ?Sized,
    {
        ExprHelp {
            name: def.name().to_string(),
            ty: def.ty().map(|ty| HelpType::from_kir(ty, names)),
            doc: def.doc().clone(),
        }
    }

    /// the answer for `def` of `tir`, its type as given
    pub fn from_tir<Program>(def: &tir::ExprDef, names: &Program) -> Self
    where
        Program: Names + ?Sized,
    {
        ExprHelp {
            name: def.name().to_string(),
            ty: Some(HelpType::from_tir(def.annotation(), names)),
            doc: def.doc().clone(),
        }
    }
}

impl<Builder, Aux> Pretty<Builder, Aux> for ExprHelp
where
    Builder: DocBuilder<Aux>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateOperator<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::text(self.name.as_str())
            .annotate_definition_variable()
            .append(Builder::space())
            .append(RcDoc::text(":").annotate_operator())
            .append(Builder::softline())
            .append(
                self.ty
                    .as_ref()
                    .map_or_else(|| RcDoc::text("?"), |ty| ty.pretty(b).group()),
            )
            .append(help_doc(&self.doc))
    }
}

// ============================================================================
// Documentation
// ============================================================================

/// the documentation of a definition under the answer of a `Help`
fn help_doc<A>(doc: &Documentation) -> RcDoc<'_, A>
where
    A: Clone,
    for<'x> RcDoc<'x, A>: AnnotateDocumentation<'x, A>,
{
    if doc.is_empty() {
        return RcDoc::nil();
    }
    let lines = doc
        .lines()
        .into_iter()
        .map(|line| RcDoc::text(line).annotate_documentation());
    RcDoc::hardline()
        .append(RcDoc::intersperse(lines, RcDoc::hardline()).group())
        .nest(2)
}
