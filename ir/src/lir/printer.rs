//! Printing of `lir`: a module in two sections, its definitions, a global
//! each (`global #id (* symbol *) := init`), then the values to make for
//! `main`, one per `eval` (`eval #id := expr`). Each node builds a document
//! annotated with what each piece is (`Ann`); a `Printer` lays it out and
//! gives each annotation its look.

use pretty::RcDoc;

use crate::printer::impl_annotate;

pub use crate::printer::{Pretty, Printer};

/// what a piece of `lir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the global defined, the value made: `#0.0` in `global #0.0 := …`
    DefinitionVariable,
    /// a global used in an expression
    ExpressionVariable,
    Number,
    /// a floating-point number
    Decimal,
    Character,
    Boolean,
    /// the symbol of a global `(* a *)`, the title of a section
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
impl_annotate!(Ann, Comment, AnnotateComment::annotate_comment);
impl_annotate!(Ann, Boolean, AnnotateBoolean::annotate_boolean);
impl_annotate!(Ann, Number, AnnotateNumber::annotate_number);
impl_annotate!(Ann, Decimal, AnnotateDecimal::annotate_decimal);
impl_annotate!(Ann, Character, AnnotateCharacter::annotate_character);

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of `lir`
pub const PLAIN: Plain = crate::printer::Plain::new();
