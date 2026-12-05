//! The characters: `'c'`, its escapes and its errors.

use super::digit::{digit, digit_hex, digit_oct};
use super::{Emitter, Lex, report};
use crate::lexing::error::Custom;
use chumsky::prelude::*;

// ============================================================================
// Character
// ============================================================================

/// an invalid escape: the error is reported and the character replaced by
/// `REPLACEMENT_CHARACTER`, so the literal stays one token
fn invalid_escape<'src>(span: SimpleSpan, emitter: &mut Emitter<'src>) -> char {
    report(emitter, span, Custom::InvalidEscape);
    char::REPLACEMENT_CHARACTER
}

/// char with number
fn escape_number_char<'src>(
    digit: impl Lex<'src, char>,
    number_digit: usize,
    radix: u32,
) -> impl Lex<'src, char> {
    let digits = digit.repeated().exactly(number_digit).collect::<String>();

    digits.validate(move |digits, e, emitter| {
        u8::from_str_radix(&digits, radix)
            .map(char::from)
            .unwrap_or_else(|_| invalid_escape(e.span(), emitter))
    })
}

fn escape_number_char_prefixed<'src>(
    prefix: char,
    digit: impl Lex<'src, char>,
    number_digit: usize,
    radix: u32,
) -> impl Lex<'src, char> {
    just(prefix).ignore_then(escape_number_char(digit, number_digit, radix))
}

fn escape_unicode_char<'src>() -> impl Lex<'src, char> {
    just('u')
        .ignore_then(
            digit_hex()
                .repeated()
                .at_least(1)
                .collect::<String>()
                .delimited_by(just('{'), just('}')),
        )
        .validate(|digits, e, emitter| {
            u32::from_str_radix(&digits, 16)
                .ok()
                .and_then(char::from_u32)
                .unwrap_or_else(|| invalid_escape(e.span(), emitter))
        })
}

/// escape char
/// ```ebnf
/// ESCAPE_CHAR := "\"
///     ( "\" | """ | "'" | "n" | "r" | "t"
///     | DIGIT{3} | "x" DIGIT_HEX{2} | "o" DIGIT_OCT{3}
///     | "u{" DIGIT_HEX+ "}" )
/// ```
/// in error (`Custom::InvalidEscape`), lexed as `REPLACEMENT_CHARACTER`: a
/// number escape above 255, a unicode one that is no character, or an
/// unknown escape
/// ```ebnf
/// INVALID_ESCAPE := "\" (DIGIT{3} | "o" DIGIT_OCT{3} | "u{" DIGIT_HEX+ "}" | <ANY>)
/// ```
fn escape_char<'src>() -> impl Lex<'src, char> {
    just('\\').ignore_then(choice((
        just('\\').to('\\'),
        just('\"').to('\"'),
        just('\'').to('\''),
        just('n').to('\n'),
        just('r').to('\r'),
        just('t').to('\t'),
        escape_number_char(digit(), 3, 10),
        escape_number_char_prefixed('x', digit_hex(), 2, 16),
        escape_number_char_prefixed('o', digit_oct(), 3, 8),
        escape_unicode_char(),
        any().validate(|_, e, emitter| invalid_escape(e.span(), emitter)),
    )))
}

/// lex character
/// ```ebnf
/// CHAR := "'" CHAR_LIT "'"
/// CHAR_LIT :=
///   ESCAPE_CHAR
/// | <ANY but "'", "\", <LF>, <CR> or <HT>>
/// ```
/// in error, the character kept (`Custom::UnescapedCharacter`) or lexed as
/// `REPLACEMENT_CHARACTER` (`Custom::EmptyCharacter`):
/// ```ebnf
/// UNESCAPED_CHARACTER := "'" ("'" | <LF> | <CR> | <HT>) "'"
/// EMPTY_CHARACTER := "''"
/// ```
pub fn character<'src>() -> impl Lex<'src, char> {
    let quote = just('\'').labelled("\"'\"");
    let lit = escape_char().or(none_of("'\\\n\r\t"));
    let unescaped = one_of("'\n\r\t").validate(|c, e, emitter| {
        report(emitter, e.span(), Custom::UnescapedCharacter);
        c
    });
    let empty = quote.then(quote).validate(|_, e, emitter| {
        report(emitter, e.span(), Custom::EmptyCharacter);
        char::REPLACEMENT_CHARACTER
    });
    lit.or(unescaped)
        .labelled("CHAR_LIT")
        .delimited_by(quote, quote)
        .or(empty)
        .labelled("CHAR")
}
