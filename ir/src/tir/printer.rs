//! Printing of `tir`: a module as `kir`, its header, then its sections
//! `types`, `expressions`, `commands`; each definition with its type as given
//! (`TypeAnnotation`), an expression without `e : T` (its type is on the
//! node). A use is shown `name@id`, its name taken from the program
//! (`Names`). Each node builds a document annotated with what each piece is
//! (`Ann`); a `Printer` lays it out and gives each annotation its
//! look.

use pretty::RcDoc;

use crate::printer::impl_annotate;

pub(crate) use crate::kir::printer::doc_of;
pub use crate::printer::{Pretty, Printer};

/// what a piece of `tir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the definition: `a@0.0` in `def a@0.0 := …`; the module in its header
    DefinitionVariable,
    /// a use in an expression, the argument of `help expr`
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
    /// the title of a section
    Comment,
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

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of `tir`
pub const PLAIN: Plain = crate::printer::Plain::new();
