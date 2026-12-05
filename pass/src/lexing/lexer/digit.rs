//! The digits of each base.

use super::Lex;
use chumsky::prelude::*;

// ============================================================================
// Digit
// ============================================================================
/// lex an ascii digit, one `is` accepts, named `label` in the errors
fn digit_where<'src>(is: fn(&char) -> bool, label: &'static str) -> impl Lex<'src, char> {
    any().filter(is).labelled(label)
}

/// lex ascii digits
pub fn digit<'src>() -> impl Lex<'src, char> {
    digit_where(char::is_ascii_digit, "DIGIT")
}

/// lex ascii hexadecimal digits
pub fn digit_hex<'src>() -> impl Lex<'src, char> {
    digit_where(char::is_ascii_hexdigit, "DIGIT_HEX")
}

/// lex ascii binary digits (0-1)
pub fn digit_bin<'src>() -> impl Lex<'src, char> {
    digit_where(|c| matches!(c, '0'..='1'), "DIGIT_BIT")
}

/// lex ascii octal digits (0-7)
pub fn digit_oct<'src>() -> impl Lex<'src, char> {
    digit_where(|c| matches!(c, '0'..='7'), "DIGIT_OCT")
}
