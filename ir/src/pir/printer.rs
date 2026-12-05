//! Printing of `pir`: the tree as it is, each token with its comments; a
//! `Paren` always prints its parentheses. Each node builds a document
//! annotated with what each piece is (`Ann`); a `Printer` lays it out and
//! gives each annotation its look.

use crate::printer::{AnnotateComment, AnnotateDocumentation, DocBuilder, impl_annotate};
use crate::token::Token;
use pretty::RcDoc;

pub use crate::printer::{Pretty, Printer};

/// what a piece of `pir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Symbol,
    /// the name defined: `a` in `def a := …`
    DefinitionVariable,
    /// a use in an expression, the argument of `Help`
    ExpressionVariable,
    /// a type name: defined and used
    TypeVariable,
    TypeBuiltin,
    Number,
    Character,
    Boolean,
    /// `(* … *)`, the delimiters too
    Comment,
    /// `(** … *)`, the delimiters too
    Documentation,
}

impl_annotate!(Ann, Keyword, AnnotateKeyword::annotate_keyword);
impl_annotate!(Ann, Symbol, AnnotateSymbol::annotate_symbol);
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
impl_annotate!(Ann, Character, AnnotateCharacter::annotate_character);
impl_annotate!(Ann, Boolean, AnnotateBoolean::annotate_boolean);
impl_annotate!(Ann, Comment, AnnotateComment::annotate_comment);
impl_annotate!(
    Ann,
    Documentation,
    AnnotateDocumentation::annotate_documentation
);

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of `pir`
pub const PLAIN: Plain = crate::printer::Plain::new();

/// a keyword and what follows it, as one group: the comments before the
/// keyword are out of the group, the break after them is a line break
pub(crate) fn keyworded<'a, K, Builder>(
    keyword: &'a Token<K>,
    content: RcDoc<'a, Builder::Annot>,
    b: &Builder,
) -> RcDoc<'a, Builder::Annot>
where
    K: Pretty<Builder>,
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>:
        AnnotateComment<'x, Builder::Annot> + AnnotateDocumentation<'x, Builder::Annot>,
{
    keyword.pretty_leading(b).append(
        keyword
            .value
            .pretty(b)
            .append(keyword.pretty_trailing(b))
            .append(Builder::softline())
            .append(content.nest(2))
            .group(),
    )
}
