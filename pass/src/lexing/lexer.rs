use crate::lexing::ErrorChumsky;
use crate::lexing::base::Base;
use crate::lexing::error::{Custom, TOKEN};
use chumsky::extra::Err;
use chumsky::prelude::*;
use chumsky::text::{Char, inline_whitespace, newline, whitespace};
use ir::builtin::Unsigned;
use ir::token;
use ir::token::{Comment, DocComment, Number, Symbol, Token, TokenKind, Trivia};
use num_bigint::BigUint;
use std::num::IntErrorKind;

// ===========================================================================
// Comment
// ===========================================================================
/// lex comment or documentation comment; comments nest, their text is kept
/// as written (nested comments included)
/// ```ebnf
/// COMMENT := "(*" COMMENT_BODY "*)"
/// DOC := "(**" COMMENT_BODY "*)"
/// COMMENT_BODY := (COMMENT | <ANY but "(*" or "*)">)*
/// ```
/// in error (`Custom::CommentNotClosed`, on the outermost "(*"), ends at the
/// end of the file:
/// ```ebnf
/// COMMENT_NOT_CLOSED := "(*" "*"? COMMENT_BODY <END>
/// ```
pub fn comment<'src>() -> impl Parser<'src, &'src str, Trivia, Err<ErrorChumsky<'src>>> {
    let start = just("(*")
        // `(**)` is an empty comment, not a documentation left open
        .ignore_then(just("*").then_ignore(just(")").not()).or_not())
        .map(|opt| opt.is_some());
    // a nested comment not closed runs to the end: only the outermost reports it
    let body = recursive(|body| {
        let nested = just("(*")
            .then(body)
            .then(just("*)").ignored().or(end()))
            .ignored();
        let other = any()
            .and_is(just("(*").not())
            .and_is(just("*)").not())
            .ignored();
        nested.or(other).repeated()
    })
    .to_slice();

    start
        .then(body)
        .then(just("*)").to(true).or(end().to(false)))
        .validate(|((is_doc, text), closed), e, emitter| {
            if !closed {
                let start = SimpleSpan::start(&e.span());
                emitter.emit(Rich::custom(
                    SimpleSpan::from(start..start + 2),
                    Custom::CommentNotClosed.message(),
                ));
            }
            if is_doc {
                DocComment::from(text).into()
            } else {
                Comment::from(text).into()
            }
        })
        .labelled("COMMENT")
}

// ===========================================================================
// Token
// ===========================================================================
pub trait WithTrivia<'src, T>: Parser<'src, &'src str, T, Err<ErrorChumsky<'src>>> + Sized {
    /// ```ebnf
    /// trivia(rule) := (BLANK_LINES | WS* COMMENT | WS* DOC)* WS* rule
    /// BLANK_LINES := (INLINE_WS* NEWLINE){2,}
    /// ```
    fn with_trivia(self) -> impl Parser<'src, &'src str, Token<T>, Err<ErrorChumsky<'src>>> {
        // a line with only spaces or tabs is blank too
        let lines = inline_whitespace()
            .then(newline())
            .repeated()
            .at_least(2)
            .to(Trivia::BlankLines);
        let comment = whitespace().ignore_then(comment());

        let trivia = (lines.or(comment)).repeated().collect::<Vec<Trivia>>();

        let rule_loc =
            self.map_with(move |value, e| (value, crate::utils::chumsky_span::span(e.span())));

        // spaces and a single newline are not trivia: the formatter only keeps
        // comments and blank lines
        trivia
            .then_ignore(whitespace())
            .then(rule_loc)
            .map(move |(items, (value, span))| Token::builder(value, span).items(items).build())
    }
}

impl<'src, T, P> WithTrivia<'src, T> for P where
    P: Parser<'src, &'src str, T, Err<ErrorChumsky<'src>>> + Sized
{
}

// ===========================================================================
// Identifier
// ===========================================================================

/// lex identifier defined in
/// [Unicode Standard Annex #31](https://www.unicode.org/reports/tr31/) named `<IDENT>` in ebnf
/// followed by quotes
/// ```ebnf
/// IDENTIFIER := <IDENT> "'"*
/// ```
pub fn identifier<'src>() -> impl Parser<'src, &'src str, String, Err<ErrorChumsky<'src>>> {
    text::unicode::ident()
        .then(just('\'').repeated().collect::<String>())
        .map(|(ident, quotes)| format!("{ident}{quotes}"))
        .labelled("IDENTIFIER")
}

// ===========================================================================
// Keyword
// ===========================================================================
/// lex a keyword: a reserved word, matched whole, never the start of a name
/// (`types`, `def'`): not followed by an IDENTIFIER character or `'`
pub fn keyword<'src>() -> impl Parser<'src, &'src str, token::Keyword, Err<ErrorChumsky<'src>>> {
    use token::Keyword;
    let name_goes_on = any().filter(|c: &char| c.is_ident_continue() || *c == '\'');
    choice((
        just("def").to(Keyword::Def),
        just("type").to(Keyword::Type),
        just("u8").to(Keyword::U8),
        just("u16").to(Keyword::U16),
        just("u32").to(Keyword::U32),
        just("u64").to(Keyword::U64),
        just("u128").to(Keyword::U128),
        just("usize").to(Keyword::Usize),
        just("bool").to(Keyword::Bool),
        just("char").to(Keyword::Char),
        just("true").to(Keyword::True),
        just("false").to(Keyword::False),
    ))
    .then_ignore(name_goes_on.not())
    .labelled("KEYWORD")
}

// ===========================================================================
// Symbol
// ===========================================================================
/// lex an operator
fn operator<'src>() -> impl Parser<'src, &'src str, Symbol, Err<ErrorChumsky<'src>>> {
    choice((
        just(":=").to(Symbol::EqDef),
        just(':').to(Symbol::Colon),
        just('(').to(Symbol::LParen),
        just(')').to(Symbol::RParen),
    ))
}

/// lex a command of a sandbox, `#` then its name, one token; another name, or
/// none, is an error (`Custom::UnknownCommand`), the token skipped (`None`)
fn command<'src>() -> impl Parser<'src, &'src str, Option<Symbol>, Err<ErrorChumsky<'src>>> {
    just('#')
        .ignore_then(identifier().or_not())
        .validate(|name, e, emitter| {
            let command = name.as_deref().and_then(Symbol::command);
            if command.is_none() {
                emitter.emit(Rich::custom(e.span(), Custom::UnknownCommand.message()));
            }
            command
        })
}

/// lex a symbol: an operator, or a command (`#` and its name), `None` for an
/// unknown command
pub fn symbol<'src>() -> impl Parser<'src, &'src str, Option<Symbol>, Err<ErrorChumsky<'src>>> {
    operator().map(Some).or(command()).labelled("SYMBOL")
}

// ===========================================================================
// Number
// ===========================================================================
/// lex ascii digits
fn digit<'src>() -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
    any()
        .filter(|c: &char| c.is_ascii_digit())
        .labelled("DIGIT")
}

/// lex ascii hexadecimal digits
fn digit_hex<'src>() -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
    any()
        .filter(|c: &char| c.is_ascii_hexdigit())
        .labelled("DIGIT_HEX")
}

/// lex ascii octal digits (0-7)
fn digit_oct<'src>() -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
    digit()
        .filter(|c: &char| *c != '8' && *c != '9')
        .labelled("DIGIT_OCT")
}

/// the digits of `rest` in base `radix`, `_` between them dropped, and the
/// index of the first character that is neither (a `_` first or last too)
fn digits_of(rest: &str, radix: u32) -> (String, Option<usize>) {
    let mut digits = String::new();
    for (i, c) in rest.char_indices() {
        let between = || {
            let next = rest[i..].chars().find(|c| *c != '_');
            !digits.is_empty() && next.is_some_and(|c| c.is_digit(radix))
        };
        match c {
            c if c.is_digit(radix) => digits.push(c),
            '_' if between() => {}
            _ => return (digits, Some(i)),
        }
    }
    (digits, None)
}

/// the type written at the end of `rest`, and `rest` without it
fn split_suffix(rest: &str) -> (&str, Option<Unsigned>) {
    let suffix = Unsigned::ALL
        .into_iter()
        .find(|ty| rest.ends_with(ty.source_name()));
    (
        &rest[..rest.len() - suffix.map_or(0, |ty| ty.source_name().len())],
        suffix,
    )
}

/// the number of `digits` in base `radix`, as a `BigUint`: read by the parser of
/// the type of the `suffix` (`u8::from_str_radix` for `u8`), else by the one of
/// `BigUint`. No digit, or an invalid one, is read as 0 (reported by the
/// caller); a number above the largest of the suffix is the error `Err(ty)`.
fn read_as(suffix: Option<Unsigned>, digits: &str, radix: u32) -> Result<BigUint, Unsigned> {
    let Some(ty) = suffix else {
        return Ok(BigUint::parse_bytes(digits.as_bytes(), radix).unwrap_or_default());
    };
    let read = match ty {
        Unsigned::U8 => u8::from_str_radix(digits, radix).map(BigUint::from),
        Unsigned::U16 => u16::from_str_radix(digits, radix).map(BigUint::from),
        Unsigned::U32 => u32::from_str_radix(digits, radix).map(BigUint::from),
        Unsigned::U64 => u64::from_str_radix(digits, radix).map(BigUint::from),
        Unsigned::U128 => u128::from_str_radix(digits, radix).map(BigUint::from),
        Unsigned::Usize => usize::from_str_radix(digits, radix).map(BigUint::from),
    };
    match read {
        Ok(value) => Ok(value),
        Err(err) if *err.kind() == IntErrorKind::PosOverflow => Err(ty),
        Err(_) => Ok(BigUint::from(0u8)),
    }
}

/// lex a number of `base`: `prefix`, then all the letters, digits and `_`
/// that follow, so that a number is never split in two tokens; the last ones
/// can be the name of an unsigned type, its suffix
/// ```ebnf
/// NUMBER_F(D) := D ("_"* D)*
/// SUFFIX := "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
/// ```
/// in error, the number read up to it: a character not a digit of its base
/// (`Custom::InvalidDigit`), or no digit after the prefix
/// (`Custom::WithoutDigit`, read as 0), or a number above the largest of its
/// suffix (`Custom::TooLarge`, read as it)
fn number_in<'src>(
    prefix: impl Parser<'src, &'src str, (), Err<ErrorChumsky<'src>>>,
    base: Base,
) -> impl Parser<'src, &'src str, (BigUint, Option<Unsigned>), Err<ErrorChumsky<'src>>> {
    let rest = any()
        .filter(|c: &char| c.is_ascii_alphanumeric() || *c == '_')
        .repeated()
        .to_slice();
    prefix
        .ignore_then(rest)
        .validate(move |rest: &str, e, emitter| {
            let span: SimpleSpan = e.span();
            let (written, suffix) = split_suffix(rest);
            let (digits, invalid) = digits_of(written, base.radix());
            if let Some(i) = invalid {
                let start = span.end - rest.len() + i;
                let len = rest[i..].chars().next().map_or(1, char::len_utf8);
                let at = SimpleSpan::from(start..start + len);
                emitter.emit(Rich::custom(at, Custom::InvalidDigit(base).message()));
            } else if digits.is_empty() {
                emitter.emit(Rich::custom(span, Custom::WithoutDigit(base).message()));
            }
            let value = read_as(suffix, &digits, base.radix()).unwrap_or_else(|ty| {
                emitter.emit(Rich::custom(span, Custom::TooLarge(ty).message()));
                BigUint::from(ty.max())
            });
            (value, suffix)
        })
}

/// lex number: decimal, or hexadecimal, octal or binary after its prefix, then
/// its suffix if it has one
/// ```ebnf
/// NUMBER := NUMBER_F(DIGIT)
///     | "0" ("x" | "X") NUMBER_F(DIGIT_HEX)
///     | "0" ("o" | "O") NUMBER_F(DIGIT_OCT)
///     | "0" ("b" | "B") NUMBER_F(DIGIT_BIT)
/// ```
pub fn number<'src>()
-> impl Parser<'src, &'src str, (BigUint, Option<Unsigned>), Err<ErrorChumsky<'src>>> {
    let prefix = |c: &'static str| just('0').then(one_of(c)).ignored();
    choice((
        number_in(prefix("xX"), Base::Hex).labelled("NUMBER_HEX"),
        number_in(prefix("oO"), Base::Oct).labelled("NUMBER_OCT"),
        number_in(prefix("bB"), Base::Bin).labelled("NUMBER_BIT"),
        number_in(digit().rewind().ignored(), Base::Dec).labelled("NUMBER_DEC"),
    ))
    .labelled("NUMBER")
}

// ===========================================================================
// Character
// ===========================================================================

/// an invalid escape: the error is reported and the character replaced by
/// `REPLACEMENT_CHARACTER`, so the literal stays one token
fn invalid_escape<'src>(
    span: SimpleSpan,
    emitter: &mut chumsky::input::Emitter<ErrorChumsky<'src>>,
) -> char {
    emitter.emit(Rich::custom(span, Custom::InvalidEscape.message()));
    char::REPLACEMENT_CHARACTER
}

/// char with number
fn escape_number_char<'src>(
    digit: impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>>,
    number_digit: usize,
    radix: u32,
) -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
    let digits = digit.repeated().exactly(number_digit).collect::<String>();

    digits.validate(move |digits, e, emitter| {
        u8::from_str_radix(&digits, radix)
            .map(char::from)
            .unwrap_or_else(|_| invalid_escape(e.span(), emitter))
    })
}

fn escape_number_char_prefixed<'src>(
    prefix: char,
    digit: impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>>,
    number_digit: usize,
    radix: u32,
) -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
    just(prefix).ignore_then(escape_number_char(digit, number_digit, radix))
}

fn escape_unicode_char<'src>() -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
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
fn escape_char<'src>() -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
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
/// CHAR_LIT := ESCAPE_CHAR | <ANY but "'", "\", <LF>, <CR> or <HT>>
/// ```
/// in error, the character kept (`Custom::UnescapedCharacter`) or lexed as
/// `REPLACEMENT_CHARACTER` (`Custom::EmptyCharacter`):
/// ```ebnf
/// UNESCAPED_CHARACTER := "'" ("'" | <LF> | <CR> | <HT>) "'"
/// EMPTY_CHARACTER := "''"
/// ```
pub fn character<'src>() -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
    let quote = just('\'').labelled("\"'\"");
    let lit = escape_char().or(none_of("'\\\n\r\t"));
    let unescaped = one_of("'\n\r\t").validate(|c, e, emitter| {
        emitter.emit(Rich::custom(e.span(), Custom::UnescapedCharacter.message()));
        c
    });
    let empty = quote.then(quote).validate(|_, e, emitter| {
        emitter.emit(Rich::custom(e.span(), Custom::EmptyCharacter.message()));
        char::REPLACEMENT_CHARACTER
    });
    lit.or(unescaped)
        .labelled("CHAR_LIT")
        .delimited_by(quote, quote)
        .or(empty)
        .labelled("CHAR")
}

// ===========================================================================
// Lexer
// ===========================================================================
/// lex a whole source, up to `EndOfInput`;
/// on a bad character, the error is recorded and lexing goes on after it
/// ```ebnf
/// tokens := (trivia(TOKEN) trailing)* trivia(EOI)
/// trailing := (INLINE_WS* COMMENT | INLINE_WS* DOC)*
/// ```
/// the comments written after a token on its line (`trailing`) go before the
/// next one
pub fn lexer<'src>() -> impl Parser<'src, &'src str, Vec<Token<TokenKind>>, Err<ErrorChumsky<'src>>>
{
    let end_of_input = || end().to(Some(TokenKind::EndOfInput)).with_trivia();
    let trailing = inline_whitespace()
        .ignore_then(comment())
        .repeated()
        .collect::<Vec<Trivia>>();

    // a token is only tried before the last comments and spaces, so the
    // recovery never reads inside them
    let token = end_of_input().not().ignore_then(
        choice((
            keyword()
                .map(TokenKind::Keyword)
                .or(identifier().map(TokenKind::Identifier))
                .map(Some),
            symbol().map(|symbol| symbol.map(TokenKind::Symbol)),
            number().map_with(|(value, suffix), e| {
                Some(TokenKind::Number(Number {
                    value,
                    suffix,
                    text: e.slice().to_string(),
                }))
            }),
            character().map(|c| Some(TokenKind::Character(c))),
        ))
        // a character that starts no token is reported as such
        .labelled(TOKEN)
        .with_trivia()
        .then(trailing)
        .map(|(mut token, trailing)| {
            token.set_trailing(trailing);
            token
        })
        .recover_with(skip_then_retry_until(any().ignored(), end())),
    );

    token
        .repeated()
        .collect::<Vec<_>>()
        .then(end_of_input())
        .map(|(tokens, end)| trailing_before_next(tokens.into_iter().chain([end])))
}

/// `tokens`, where the trailing comments of a token go first in the trivia of
/// the next one; a token skipped (`None`) is dropped, its trivia going to the
/// next one
fn trailing_before_next(
    tokens: impl Iterator<Item = Token<Option<TokenKind>>>,
) -> Vec<Token<TokenKind>> {
    let mut carried = Vec::new();
    tokens
        .filter_map(|mut token| {
            if !carried.is_empty() {
                let leading = carried.drain(..).chain(token.take_leading()).collect();
                token.set_leading(leading);
            }
            let Some(value) = token.value.take() else {
                carried = token.take_leading();
                carried.extend(token.take_trailing());
                return None;
            };
            carried = token.take_trailing();
            Some(token.map(|_| value))
        })
        .collect()
}
