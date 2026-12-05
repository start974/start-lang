//! `pir` → `pir`: the code as the formatter writes it, printed afterwards;
//! used by the formatter only.
//!
//! - the parentheses that change nothing removed: around a whole expression,
//!   or right inside other parentheses; kept around the typed expression of
//!   a typed expression (`(e : A) : B`);
//! - parentheses with a comment before one of them kept: no comment is lost;
//! - a comment trimmed: its non-empty lines, trimmed, one space after `(*`
//!   and before `*)`;
//! - a documentation read as markdown, written back by the printer: one
//!   space after `(**` and before `*)`; a block of startlang in it (no tag,
//!   or `startlang`) formatted, written without its tag, as written if it
//!   has an error;
//! - a number in its base, the prefix and the digits in lowercase, the `_`
//!   written again: by 3 in decimal and octal, by 4 in hexadecimal and binary
//!   (`0XA_b` → `0xab`, `1000000` → `1_000_000`).
//!
//! The layout (lines, indentation) is the printer's.
//!
//! Structural only: no error.

mod formatter;

// ============================================================================
// Formatting
// ============================================================================

/// `pir` → `pir`: `pir.format()`
pub trait Formatting {
    /// format every command of the file; structural: no error
    fn format(self) -> Self;
}
