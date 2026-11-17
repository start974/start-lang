use crate::lexing::ErrorChumsky;
use crate::lexing::error::{Base, Custom, TOKEN};
use chumsky::extra::Err;
use chumsky::prelude::*;
use chumsky::text::{inline_whitespace, newline, whitespace};
use ir::location::Span;
use ir::token;
use ir::token::{Comment, DocComment, Number, Token, TokenKind, Trivia};
use num_bigint::BigUint;
use std::rc::Rc;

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

        let rule_loc = self.map_with(move |value, e| {
            let span: SimpleSpan = e.span();
            (value, Span::new(span.start, span.end))
        });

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
/// keywords are identifiers here, the parser recognizes them
pub fn identifier<'src>() -> impl Parser<'src, &'src str, String, Err<ErrorChumsky<'src>>> {
    text::unicode::ident()
        .then(just('\'').repeated().collect::<String>())
        .map(|(ident, quotes)| format!("{ident}{quotes}"))
        .labelled("IDENTIFIER")
}

// ===========================================================================
// Command
// ===========================================================================
/// lex a command of a sandbox, `#` then its name, one token; another name, or
/// none, is an error (`Custom::UnknownCommand`), the token skipped (`None`)
/// ```ebnf
/// COMMAND := "#" IDENTIFIER
/// ```
pub fn command<'src>()
-> impl Parser<'src, &'src str, Option<token::Command>, Err<ErrorChumsky<'src>>> {
    just('#')
        .ignore_then(identifier().or_not())
        .validate(|name, e, emitter| {
            let command = name.as_deref().and_then(token::Command::of);
            if command.is_none() {
                emitter.emit(Rich::custom(e.span(), Custom::UnknownCommand.message()));
            }
            command
        })
        .labelled("COMMAND")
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

/// lex ascii binary digits (0-1)
fn digit_bin<'src>() -> impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>> {
    any()
        .filter(|c: &char| *c == '0' || *c == '1')
        .labelled("DIGIT_BIT")
}

/// lex digits separated by `_`
/// ```ebnf
/// NUMBER_F(D) := D ("_"* D)*
/// ```
fn number_f<'src>(
    radix: u32,
    digit: impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>>,
) -> impl Parser<'src, &'src str, BigUint, Err<ErrorChumsky<'src>>> {
    let digit = Rc::new(digit);
    let underscores = just('_').repeated();

    digit
        .clone()
        .then(
            underscores
                .ignore_then(digit)
                .repeated()
                .collect::<String>(),
        )
        .map(move |(digit1, digits2)| {
            let number_str = format!("{digit1}{digits2}");
            BigUint::parse_bytes(number_str.as_bytes(), radix)
                .expect("the digits were checked by the lexer")
        })
}

/// lex number with a base; without a digit, the error `without_digit`
fn number_base_prefixed<'src>(
    prefix_lower: char,
    prefix_upper: char,
    radix: u32,
    digit: impl Parser<'src, &'src str, char, Err<ErrorChumsky<'src>>>,
    without_digit: Custom,
) -> impl Parser<'src, &'src str, BigUint, Err<ErrorChumsky<'src>>> {
    let prefix = just("0").then(just(prefix_lower).or(just(prefix_upper)));
    prefix
        .ignore_then(number_f(radix, digit).or_not())
        .validate(move |number, e, emitter| {
            number.unwrap_or_else(|| {
                emitter.emit(Rich::custom(e.span(), without_digit.message()));
                BigUint::default()
            })
        })
}

/// lex number `digit ( digit | _)*
fn number_dec<'src>() -> impl Parser<'src, &'src str, BigUint, Err<ErrorChumsky<'src>>> {
    number_f(10, digit()).labelled("NUMBER_DEC")
}
/// lex hexadecimal number `"0" ("x" | "X") digit_hex ( digit_hex | _)*`
pub fn number_hex<'src>() -> impl Parser<'src, &'src str, BigUint, Err<ErrorChumsky<'src>>> {
    number_base_prefixed('x', 'X', 16, digit_hex(), Custom::WithoutDigit(Base::Hex))
        .labelled("NUMBER_HEX")
}

/// lex octal number `"0" ("o" | "O") digit_oct ( digit_oct | _)*`
pub fn number_oct<'src>() -> impl Parser<'src, &'src str, BigUint, Err<ErrorChumsky<'src>>> {
    number_base_prefixed('o', 'O', 8, digit_oct(), Custom::WithoutDigit(Base::Oct))
        .labelled("NUMBER_OCT")
}

/// lex binary number `"0" ("b" | "B") digit_bin ( digit_bin | _)*`
pub fn number_bin<'src>() -> impl Parser<'src, &'src str, BigUint, Err<ErrorChumsky<'src>>> {
    number_base_prefixed('b', 'B', 2, digit_bin(), Custom::WithoutDigit(Base::Bin))
        .labelled("NUMBER_BIT")
}

/// lex number
/// in error (`Custom::WithoutDigit`, with its `Base`), lexed as 0: a base prefix without
/// a digit of its base after it
/// ```ebnf
/// NUMBER_WITHOUT_DIGIT := "0" ("x" | "X" | "o" | "O" | "b" | "B")
/// ```
pub fn number<'src>() -> impl Parser<'src, &'src str, BigUint, Err<ErrorChumsky<'src>>> {
    // lex decimal number or hexadecimal or octal or binary
    choice((number_hex(), number_oct(), number_bin(), number_dec())).labelled("NUMBER")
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
/// CHAR_LIT := ESCAPE_CHAR | <ANY but "'", "\", <LF>, <CR> or <TAB>>
/// ```
/// in error, the character kept (`Custom::UnescapedCharacter`) or lexed as
/// `REPLACEMENT_CHARACTER` (`Custom::EmptyCharacter`):
/// ```ebnf
/// UNESCAPED_CHARACTER := "'" ("'" | <LF> | <CR> | <TAB>) "'"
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
// Operator
// ===========================================================================
/// lex operators
pub fn operator<'src>() -> impl Parser<'src, &'src str, token::Operator, Err<ErrorChumsky<'src>>> {
    choice((
        just("?").to(token::Operator::Help),
        just(":=").to(token::Operator::EqDef),
        just(':').to(token::Operator::Colon),
        just('(').to(token::Operator::LParen),
        just(')').to(token::Operator::RParen),
        just('.').to(token::Operator::Dot),
    ))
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
/// the comments written after a `.` on its line are its own (`trailing`):
/// they document nothing after it; after another token, they go before the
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
            operator().map(|op| Some(TokenKind::Operator(op))),
            command().map(|command| command.map(TokenKind::Command)),
            identifier().map(|name| Some(TokenKind::Identifier(name))),
            number().map_with(|value, e| {
                Some(TokenKind::Number(Number {
                    value,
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
            token.trailing = trailing;
            token
        })
        .recover_with(skip_then_retry_until(any().ignored(), end())),
    );

    token
        .repeated()
        .collect::<Vec<_>>()
        .then(end_of_input())
        .map(|(tokens, end)| only_the_dot_trailing(tokens.into_iter().chain([end])))
}

/// `tokens`, where only a `.` keeps its trailing comments: those of another
/// token go first in the trivia of the next one; a token skipped (`None`) is
/// dropped, its trivia going to the next one
fn only_the_dot_trailing(
    tokens: impl Iterator<Item = Token<Option<TokenKind>>>,
) -> Vec<Token<TokenKind>> {
    let mut carried = Vec::new();
    tokens
        .filter_map(|mut token| {
            if !carried.is_empty() {
                token.leading = carried.drain(..).chain(token.leading).collect();
            }
            let Some(value) = token.value else {
                carried = token.leading.into_iter().chain(token.trailing).collect();
                return None;
            };
            if value != TokenKind::Operator(token::Operator::Dot) {
                carried = std::mem::take(&mut token.trailing);
            }
            Some(Token {
                leading: token.leading,
                value,
                span: token.span,
                trailing: token.trailing,
            })
        })
        .collect()
}
