//! One trait per kind of piece the IRs annotate: it annotates a document with
//! the annotation of its kind (`doc.annotate_number()`). A trait is
//! implemented on the documents of each IR (`impl_annotate!`); the code
//! shared by several IRs asks for the ones it needs, on the documents of the
//! annotations it is given (`for<'x> RcDoc<'x, A>: AnnotateNumber<'x, A>`).

use pretty::RcDoc;

// ============================================================================
// Annotations
// ============================================================================

/// annotates a keyword: `def`, `type`, `eval`, …
pub trait AnnotateKeyword<'a, A> {
    /// `self`, annotated as a keyword: `def`, `type`, `eval`, …
    fn annotate_keyword(self) -> RcDoc<'a, A>;
}

/// annotates a symbol: `:=`, `:`, `(`, `)`
pub trait AnnotateSymbol<'a, A> {
    /// `self`, annotated as a symbol: `:=`, `:`, `(`, `)`
    fn annotate_symbol(self) -> RcDoc<'a, A>;
}

/// annotates the name a definition defines
pub trait AnnotateDefinitionVariable<'a, A> {
    /// `self`, annotated as the name a definition defines
    fn annotate_definition_variable(self) -> RcDoc<'a, A>;
}

/// annotates a use of a name in an expression
pub trait AnnotateExpressionVariable<'a, A> {
    /// `self`, annotated as a use of a name in an expression
    fn annotate_expression_variable(self) -> RcDoc<'a, A>;
}

/// annotates a type name: defined and used
pub trait AnnotateTypeVariable<'a, A> {
    /// `self`, annotated as a type name: defined and used
    fn annotate_type_variable(self) -> RcDoc<'a, A>;
}

/// annotates a builtin type
pub trait AnnotateTypeBuiltin<'a, A> {
    /// `self`, annotated as a builtin type
    fn annotate_type_builtin(self) -> RcDoc<'a, A>;
}

/// annotates an integer
pub trait AnnotateNumber<'a, A> {
    /// `self`, annotated as an integer
    fn annotate_number(self) -> RcDoc<'a, A>;
}

/// annotates a floating-point number
pub trait AnnotateDecimal<'a, A> {
    /// `self`, annotated as a floating-point number
    fn annotate_decimal(self) -> RcDoc<'a, A>;
}

/// annotates a character between quotes
pub trait AnnotateCharacter<'a, A> {
    /// `self`, annotated as a character between quotes
    fn annotate_character(self) -> RcDoc<'a, A>;
}

/// annotates `true`, `false`
pub trait AnnotateBoolean<'a, A> {
    /// `self`, annotated as `true`, `false`
    fn annotate_boolean(self) -> RcDoc<'a, A>;
}

/// annotates a documentation comment `(** … *)`, the delimiters too
pub trait AnnotateDocumentation<'a, A> {
    /// `self`, annotated as a documentation comment `(** … *)`, the delimiters too
    fn annotate_documentation(self) -> RcDoc<'a, A>;
}

/// annotates a comment `(* … *)`, the delimiters too
pub trait AnnotateComment<'a, A> {
    /// `self`, annotated as a comment `(* … *)`, the delimiters too
    fn annotate_comment(self) -> RcDoc<'a, A>;
}

/// annotates a node in error
pub trait AnnotateError<'a, A> {
    /// `self`, annotated as a node in error
    fn annotate_error(self) -> RcDoc<'a, A>;
}

/// annotates the name of a kind of token (`IDENTIFIER`) or a parenthesis
/// around its value
pub trait AnnotateKind<'a, A> {
    /// `self`, annotated as the name of a kind or a parenthesis around its value
    fn annotate_kind(self) -> RcDoc<'a, A>;
}

/// annotates the value of an identifier or a keyword
pub trait AnnotateIdentifier<'a, A> {
    /// `self`, annotated as the value of an identifier or a keyword
    fn annotate_identifier(self) -> RcDoc<'a, A>;
}

// ============================================================================
// Implementation
// ============================================================================

/// `impl $trait for RcDoc<$ann>`: its function annotates the document with
/// `$variant`
/// (`impl_annotate!(Ann, Boolean, AnnotateBoolean::annotate_boolean)`)
macro_rules! impl_annotate {
    ($ann:ident, $variant:ident, $trait:ident::$fn:ident) => {
        impl<'a> $crate::printer::$trait<'a, $ann> for ::pretty::RcDoc<'a, $ann> {
            fn $fn(self) -> ::pretty::RcDoc<'a, $ann> {
                self.annotate($ann::$variant)
            }
        }
    };
}

pub(crate) use impl_annotate;
