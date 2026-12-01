//! Printing of the tokens: one per line, its kind and its value
//! (`IDENTIFIER(a)`), with the comments and blank lines written around it.
//! Each piece is annotated with what it is (`Ann`); a `Printer` lays it out
//! and gives each annotation its look.

use pretty::RcDoc;

use crate::printer::impl_annotate;

pub use crate::printer::{Pretty, Printer};

/// what a piece of the tokens is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    /// `IDENTIFIER`, `KEYWORD`, `NUMBER`, `CHAR`, `END_OF_INPUT`, and the
    /// parentheses around the value
    Kind,
    Identifier,
    Number,
    Character,
    Operator,
    /// `(* … *)`, the delimiters too
    Comment,
    /// `(** … *)`, the delimiters too
    Documentation,
}

impl_annotate!(Ann, Kind, AnnotateKind::annotate_kind);
impl_annotate!(Ann, Identifier, AnnotateIdentifier::annotate_identifier);
impl_annotate!(Ann, Number, AnnotateNumber::annotate_number);
impl_annotate!(Ann, Character, AnnotateCharacter::annotate_character);
impl_annotate!(Ann, Operator, AnnotateOperator::annotate_operator);
impl_annotate!(Ann, Comment, AnnotateComment::annotate_comment);
impl_annotate!(
    Ann,
    Documentation,
    AnnotateDocumentation::annotate_documentation
);

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of the tokens
pub const PLAIN: Plain = crate::printer::Plain::new();
