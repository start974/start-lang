//! Printing of `kir`: a module, its header (`module name@id`, its
//! documentation), then three sections: its type definitions and
//! expression definitions in the order of their ids, the fresh ones `_@id`;
//! its commands, a definition placed by a `define`. A use is shown
//! `name@id`, its name taken from the program (`Names`). Each node builds a
//! document annotated with what each piece is (`Ann`); a `Printer` lays it
//! out and gives each annotation its look.

use crate::kir::Documented;
use crate::printer::{AnnotateDocumentation, DocBuilder};
use pretty::RcDoc;

use crate::printer::impl_annotate;

pub use crate::printer::{Pretty, Printer};

/// what a piece of `kir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the definition: `a@0.0` in `def a@0.0 := …`; the module in its header
    DefinitionVariable,
    /// a use in an expression, the argument of `help`
    ExpressionVariable,
    /// a type: defined and used
    TypeVariable,
    TypeBuiltin,
    Number,
    /// a floating-point number
    Decimal,
    Character,
    Boolean,
    /// `(** … *)`, the delimiters too
    Documentation,
    /// the title of a section, `(* left out *)`
    Comment,
    /// a node in error, `<error>`
    Error,
}

impl_annotate!(Ann, Keyword, AnnotateKeyword::annotate_keyword);
impl_annotate!(Ann, Operator, AnnotateOperator::annotate_operator);
impl_annotate!(
    Ann,
    DefinitionVariable,
    AnnotateDefinitionVariable::annotate_definition_variable
);
impl_annotate!(
    Ann,
    ExpressionVariable,
    AnnotateExpressionVariable::annotate_expression_variable
);
impl_annotate!(
    Ann,
    TypeVariable,
    AnnotateTypeVariable::annotate_type_variable
);
impl_annotate!(Ann, TypeBuiltin, AnnotateTypeBuiltin::annotate_type_builtin);
impl_annotate!(Ann, Number, AnnotateNumber::annotate_number);
impl_annotate!(Ann, Decimal, AnnotateDecimal::annotate_decimal);
impl_annotate!(Ann, Character, AnnotateCharacter::annotate_character);
impl_annotate!(Ann, Boolean, AnnotateBoolean::annotate_boolean);
impl_annotate!(
    Ann,
    Documentation,
    AnnotateDocumentation::annotate_documentation
);
impl_annotate!(Ann, Comment, AnnotateComment::annotate_comment);
impl_annotate!(Ann, Error, AnnotateError::annotate_error);

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of `kir`
pub const PLAIN: Plain = crate::printer::Plain::new();

/// the documentation of a definition, if it has one
pub(crate) fn doc_of<'a, B, Aux>(b: &B, def: &'a impl Documented) -> Option<RcDoc<'a, B::Annot>>
where
    B: DocBuilder<Aux>,
    for<'x> RcDoc<'x, B::Annot>: AnnotateDocumentation<'x, B::Annot>,
{
    let doc = def.doc();
    (!doc.is_empty()).then(|| doc.pretty(b))
}
