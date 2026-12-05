//! `Annotation`: what a piece of a printed document is. One enum for every IR: a node
//! annotates the pieces it builds (`.annotate(Annotation::Keyword)`), a `Printer`
//! gives each annotation its look.

use pretty::RcDoc;

// ============================================================================
// Annotations
// ============================================================================

/// what a piece of a printed document is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Annotation {
    /// a keyword: `def`, `type`, `#eval`, …
    Keyword,
    /// a symbol: `:=`, `:`, `(`, `)`
    Symbol,
    /// the name a definition defines (`a@0.0` in `def a@0.0 := …`; the module in
    /// its header)
    DefinitionVariable,
    /// a use in an expression, the argument of `help expr`
    ExpressionVariable,
    /// a type: defined and used
    TypeVariable,
    /// a built-in type: `u8`, `bool`, …
    TypeBuiltin,
    /// an integer
    Number,
    /// a floating-point number
    Decimal,
    /// a character
    Character,
    /// a boolean
    Boolean,
    /// `(** … *)`, the delimiters too
    Documentation,
    /// `(* … *)`, the delimiters too; the title of a section
    Comment,
    /// a piece that only one IR has
    Special(Special),
}

/// the annotations that only one IR has
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Special {
    /// a node in error, `<error>` (`kir`)
    Error,
    /// the kind of a token: `IDENTIFIER`, `KEYWORD`, `NUMBER`, … and the
    /// parentheses around its value (the tokens)
    TokenKind,
    /// the value of an identifier or a keyword (the tokens)
    TokenIdentifier,
}

/// the annotated document of a part of an IR
pub type Doc<'a> = RcDoc<'a, Annotation>;
