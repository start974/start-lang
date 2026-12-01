//! Printing of `tir`: a module as `kir`, its header, then its sections
//! `types`, `expressions`, `commands`; each definition with its type as given
//! (`TypeAnnotation`), an expression without `e : T` (its type is on the
//! node). A use is shown `name@id`, its name taken from the program
//! (`Names`). Each node builds a document annotated with what each piece is
//! (`Ann`); a `Printer` lays it out and gives each annotation its
//! look.

use crate::tir::Documented;
use pretty::RcDoc;
use std::borrow::Cow;

pub use crate::kir::printer::In;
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

pub type Doc<'a> = RcDoc<'a, Ann>;

/// no look: each piece as is (`Printer::string_of`, …)
pub type Plain = crate::printer::Plain<Ann>;

/// the `Plain` printer of `tir`
pub const PLAIN: Plain = crate::printer::Plain::new();

// ============================================================================
// One function by annotation: what it takes, the document it builds
// ============================================================================

/// a keyword: `def`, `type`, `eval`, `typeof`, `help`, `module`, …
pub fn keyword<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Keyword)
}

/// an operator: `:=`, `:`
pub fn operator<'a>(text: &'static str) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Operator)
}

/// the definition: its name, `a@0.0`; the module in its header
pub fn definition_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::DefinitionVariable)
}

/// a use in an expression
pub fn expression_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::ExpressionVariable)
}

/// a type: defined and used
pub fn type_variable<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::TypeVariable)
}

/// a builtin type
pub fn type_builtin<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::TypeBuiltin)
}

/// the title of a section
pub fn comment<'a>(text: impl Into<Cow<'a, str>>) -> Doc<'a> {
    RcDoc::text(text).annotate(Ann::Comment)
}

/// the documentation of a definition, if it has one
pub(crate) fn doc_of(def: &impl Documented) -> Option<Doc<'_>> {
    let doc = def.doc();
    (!doc.is_empty()).then(|| doc.doc_comment(Ann::Documentation))
}
