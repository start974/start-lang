//! `Lexing`: the tokens of a source, its errors read by `Diagnostic`

use diagnostic::Partial;
use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
use diagnostic::{Diagnostic as _, Message};
use ir::location::{FileKind, SourceId, Spanned as _};
use ir::token::{Comment, DocComment, Number, Token, TokenKind, TokenStream, Trivia};
use num_bigint::BigUint;
use pass::lexing::{Error, Lexing};

/// `text` lexed, with its errors
fn lexed(text: &str) -> Partial<TokenStream, Error> {
    text.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
}

/// the tokens of `text`, lexed without error
fn tokens_of(text: &str) -> TokenStream {
    // panics with a lexing error
    lexed(text).get()
}

/// `msg` as written, none if it says nothing
fn shown(msg: Message) -> Option<String> {
    (!msg.is_nil()).then(|| Plain::default().message(&msg, Part::Text))
}

fn tokens(text: &str) -> Vec<TokenKind> {
    tokens_of(text)
        .into_iter()
        .map(|token| token.value)
        .collect()
}

#[test]
fn whole_source_up_to_end_of_input() {
    let tokens = tokens("#eval 1\n#eval 2  (* end *)\n");
    assert_eq!(tokens.len(), 5);
    assert_eq!(tokens[4], TokenKind::EndOfInput);
}

/// the trivia before the first token of `text`
fn leading(text: &str) -> Vec<Trivia> {
    tokens_of(text).into_iter().next().unwrap().take_leading()
}

#[test]
fn documentation_stuck_to_the_definition() {
    assert_eq!(
        leading("(** doc of a *)\ndef a := 1"),
        vec![DocComment::from(" doc of a ").into()]
    );
}

#[test]
fn documentation_separated_by_a_blank_line() {
    // the module documentation: the blank line after it is kept
    assert_eq!(
        leading("(** module *)\n\n(** doc of a *)\ndef a := 1"),
        vec![
            DocComment::from(" module ").into(),
            Trivia::BlankLines(1),
            DocComment::from(" doc of a ").into(),
        ]
    );
}

#[test]
fn blank_lines_as_written() {
    assert_eq!(leading("\n\n\n\ndef a := 1"), vec![Trivia::BlankLines(3)]);
    // alone before a comment too
    assert_eq!(
        leading("\n\n\n(* c *)\ndef a := 1"),
        vec![Trivia::BlankLines(2), Comment::from(" c ").into()]
    );
}

#[test]
fn blank_line_with_spaces() {
    assert_eq!(
        leading("(** module *)\n  \t\ndef a := 1"),
        vec![DocComment::from(" module ").into(), Trivia::BlankLines(1)]
    );
}

/// the tokens of `text`, up to `EndOfInput`
fn lex(text: &str) -> Vec<Token<TokenKind>> {
    tokens_of(text).into_iter().collect()
}

#[test]
fn comments_after_a_token_go_before_the_next() {
    // after `#eval`: before `1`; on the line after `1`: before `def`
    let tokens = lex("#eval (* x *) 1\n(* c *) def b := 2");
    assert!(tokens.iter().all(|token| token.trailing().is_empty()));
    assert_eq!(tokens[1].leading(), vec![Comment::from(" x ").into()]);
    assert_eq!(tokens[2].leading(), vec![Comment::from(" c ").into()]);
}

#[test]
fn tokens_keep_their_source() {
    let tokens = tokens_of("#eval 1");
    assert_eq!(tokens.source(), &SourceId::File("test.snbx".into()));
}

#[test]
fn spans_are_positions_in_the_source() {
    let tokens = tokens_of("  #eval 1");
    assert_eq!(tokens.iter().next().unwrap().span().start(), 2);
}

/// the text, recovery and help of the only error of `text`, and its tokens
fn only_error(text: &str) -> ([Option<String>; 3], Vec<Token<TokenKind>>) {
    let (tokens, errors): (_, Vec<_>) = lexed(text).into();
    assert_eq!(errors.len(), 1, "{text}");
    let err = errors.into_iter().next().unwrap();
    (
        [shown(err.text()), shown(err.recovery()), shown(err.help())],
        tokens.into_iter().collect(),
    )
}

#[test]
fn invalid_escape_is_one_error_and_keeps_the_character() {
    for text in ["'\\300'", "'\\u{D800}'"] {
        let (messages, tokens) = only_error(text);
        assert_eq!(
            messages,
            [
                Some("invalid escape character.".into()),
                Some("the escape is replaced by '\u{FFFD}'".into()),
                Some("write one of the escapes of the note".into()),
            ]
        );
        let [_, expected, _] = text_and_found(text);
        assert_eq!(
            expected.as_deref(),
            Some(
                r#"- "\\"
- "\""
- "\'"
- "\n"
- "\r"
- "\t"
- "\" DIGIT{3}
- "\x" DIGIT_HEX{2}
- "\o" DIGIT_OCT{3}
- "\u{" DIGIT_HEX+ "}""#
            )
        );
        let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
        assert_eq!(
            tokens,
            vec![
                TokenKind::Character(char::REPLACEMENT_CHARACTER),
                TokenKind::EndOfInput
            ]
        );
    }
}

#[test]
fn comment_not_closed_ends_at_the_end_of_the_file() {
    let (messages, tokens) = only_error("#eval 1 (* abc");
    assert_eq!(
        messages,
        [
            Some("comment not closed.".into()),
            Some("the comment ends at the end of the file".into()),
            Some("close the comment".into()),
        ]
    );
    let [_, expected, _] = text_and_found("(* abc");
    assert_eq!(expected.as_deref(), Some(r#""*)""#));
    let end = tokens.last().unwrap();
    assert_eq!(end.value, TokenKind::EndOfInput);
    assert_eq!(end.leading(), vec![Comment::from(" abc").into()]);
}

#[test]
fn comments_nest() {
    assert_eq!(
        leading("(* a (* b *) c *) def"),
        vec![Comment::from(" a (* b *) c ").into()]
    );
    assert_eq!(
        leading("(** a (* b *) *) def"),
        vec![DocComment::from(" a (* b *) ").into()]
    );
}

#[test]
fn empty_comment() {
    assert_eq!(leading("(**) def"), vec![Comment::from("").into()]);
    assert_eq!(leading("(***) def"), vec![DocComment::from("").into()]);
}

#[test]
fn nested_comment_not_closed_is_one_error() {
    let (messages, tokens) = only_error("(* a (* b *)");
    assert_eq!(messages[0].as_deref(), Some("comment not closed."));
    assert_eq!(
        tokens.last().unwrap().leading(),
        vec![Comment::from(" a (* b *)").into()]
    );
}

/// the number token of `text`, alone with the end of input
fn number(value: u32, text: &str) -> TokenKind {
    TokenKind::Number(Number {
        value: value.into(),
        suffix: None,
        text: text.into(),
    })
}

#[test]
fn base_prefix_without_digit_is_read_as_zero() {
    for (text, base, digits) in [
        ("0x", "hexadecimal", "- [0..9]\n- [A..F]\n- [a..f]"),
        ("0o", "octal", "[0..7]"),
        ("0b", "binary", "[0..1]"),
    ] {
        let (messages, tokens) = only_error(text);
        // the digits of its base, in the note
        let [_, expected, _] = text_and_found(text);
        assert_eq!(expected.as_deref(), Some(digits), "{text}");
        assert_eq!(
            messages,
            [
                Some(format!("{base} number without digit.")),
                Some("the number is read as 0".into()),
                Some("write at least one digit of its base after the prefix".into()),
            ],
            "{text}"
        );
        let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
        assert_eq!(tokens, [number(0, text), TokenKind::EndOfInput], "{text}");
    }
}

#[test]
fn an_invalid_digit_is_one_error_and_one_token() {
    // read up to the invalid digit; the rest stays in the token
    for (text, value, base, found) in [
        ("0b12", 1, "binary", "2"),
        ("0b22", 0, "binary", "2"),
        ("0o78", 7, "octal", "8"),
        ("0x1g", 1, "hexadecimal", "g"),
        ("12ab", 12, "decimal", "a"),
        // a `_` only between digits
        ("1_", 1, "decimal", "_"),
        ("0x_1", 0, "hexadecimal", "_"),
    ] {
        let (messages, tokens) = only_error(text);
        assert_eq!(
            messages,
            [
                Some(format!("invalid {base} digit.")),
                Some("the number is read up to it".into()),
                Some("write only digits of its base, with `_` between them".into()),
            ],
            "{text}"
        );
        let [_, _, found_message] = text_and_found(text);
        assert_eq!(found_message, Some(format!("\"{found}\"")), "{text}");
        let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
        assert_eq!(
            tokens,
            [number(value, text), TokenKind::EndOfInput],
            "{text}"
        );
    }
    // `_` between digits is no error
    assert_eq!(tokens("0b1_0"), [number(2, "0b1_0"), TokenKind::EndOfInput]);
}

#[test]
fn character_errors_are_one_error_and_keep_the_token() {
    let unescaped = [
        "unescaped character.",
        "the character is kept",
        "write it as one of the escapes of the note",
    ];
    let empty = [
        "empty character.",
        "the character is replaced by '\u{FFFD}'",
        "write a character between the quotes",
    ];
    let invalid = [
        "invalid escape character.",
        "the escape is replaced by '\u{FFFD}'",
        "write one of the escapes of the note",
    ];
    let replaced = char::REPLACEMENT_CHARACTER;
    for (text, messages, kept) in [
        ("'''", unescaped, '\''),
        ("'\n'", unescaped, '\n'),
        ("'\r'", unescaped, '\r'),
        ("'\t'", unescaped, '\t'),
        ("''", empty, replaced),
        (r"'\q'", invalid, replaced),
    ] {
        let (found, tokens) = only_error(text);
        assert_eq!(found, messages.map(|msg| Some(msg.into())), "{text:?}");
        let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
        assert_eq!(
            tokens,
            vec![TokenKind::Character(kept), TokenKind::EndOfInput],
            "{text:?}"
        );
    }
}

#[test]
fn each_lexing_error_its_code_and_title() {
    for (text, code, title) in [
        ("~", 2, "Unexpected character"),
        ("#evl", 3, "Unknown query"),
        ("(* a", 4, "Comment not closed"),
        ("0x", 5, "Number without digit"),
        ("0b12", 6, "Invalid digit"),
        (r"'\q'", 7, "Invalid escape"),
        ("'''", 8, "Unescaped character"),
        ("''", 9, "Empty character"),
    ] {
        let errors = Vec::from(lexed(text));
        let err = errors.into_iter().next().expect("an error");
        let header = Plain::default().message(&err.title(), Part::Head);
        assert_eq!((err.code(), header.as_str()), (code, title), "{text}");
        assert_eq!(err.name(), format!("LEX-{code:03}"), "{text}");
    }
}

#[test]
fn a_query_is_one_token() {
    use ir::token::Query;
    assert_eq!(
        tokens("#eval eval"),
        vec![
            TokenKind::Query(Query::Eval),
            // without `#`, a name
            TokenKind::Identifier("eval".into()),
            TokenKind::EndOfInput,
        ]
    );
}

#[test]
fn an_unknown_query_is_one_error_and_skipped() {
    let (messages, tokens) = only_error("(* c *) #evl 1");
    assert_eq!(
        messages,
        [
            Some("unknown query.".into()),
            Some("the query is skipped".into()),
            Some("write one of the queries of the note".into()),
        ]
    );
    // the queries available, in the note
    let [_, expected, _] = text_and_found("#evl 1");
    assert_eq!(
        expected.as_deref(),
        Some("- \"#eval\"\n- \"#check\"\n- \"#help\"")
    );
    // its comment goes to the next token
    let one = Number {
        value: 1u8.into(),
        suffix: None,
        text: "1".into(),
    };
    assert_eq!(tokens[0].value, TokenKind::Number(one));
    assert_eq!(tokens[0].leading(), vec![Comment::from(" c ").into()]);
}

#[test]
fn a_dollar_is_an_unexpected_character() {
    let (messages, _) = only_error("$ 1");
    assert_eq!(messages[0], Some("unexpected character.".into()));
}

#[test]
fn a_hash_without_its_name_is_an_unknown_query() {
    // the space ends the token: `eval` alone is a name
    let (messages, tokens) = only_error("# eval");
    assert_eq!(messages[0], Some("unknown query.".into()));
    assert_eq!(tokens[0].value, TokenKind::Identifier("eval".into()));
}

#[test]
fn escaped_characters() {
    assert_eq!(
        tokens(r"'\'' '\n' '\\' 'é'"),
        vec![
            TokenKind::Character('\''),
            TokenKind::Character('\n'),
            TokenKind::Character('\\'),
            TokenKind::Character('é'),
            TokenKind::EndOfInput,
        ]
    );
}

#[test]
fn numbers_in_every_base_with_underscores() {
    let written = "42 1_000 0xff 0XA_b 0o17 0O7_7 0b101 0B1__0 007";
    let numbers: Vec<_> = tokens(written)
        .into_iter()
        .filter_map(|token| match token {
            TokenKind::Number(n) => Some((u32::try_from(&n.value).unwrap(), n.text)),
            TokenKind::Identifier(_)
            | TokenKind::Keyword(_)
            | TokenKind::Symbol(_)
            | TokenKind::Query(_)
            | TokenKind::Decimal(_)
            | TokenKind::Character(_)
            | TokenKind::EndOfInput => None,
        })
        .collect();
    let values: Vec<_> = numbers.iter().map(|(value, _)| *value).collect();
    let texts: Vec<_> = numbers.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(values, [42, 1000, 255, 171, 15, 63, 5, 2, 7]);
    assert_eq!(texts, written.split(' ').collect::<Vec<_>>());
}

#[test]
fn identifiers_unicode_and_quoted() {
    assert_eq!(
        tokens("x x' f'' _a été αβ"),
        ["x", "x'", "f''", "_a", "été", "αβ"]
            .map(|name| TokenKind::Identifier(name.into()))
            .into_iter()
            .chain([TokenKind::EndOfInput])
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_reserved_word_is_a_keyword() {
    use ir::token::Keyword;
    // a quote or another letter makes it a name again
    assert_eq!(
        tokens("def def' type types main mains u8 u128 usize u8x true"),
        [
            TokenKind::Keyword(Keyword::Def),
            TokenKind::Identifier("def'".into()),
            TokenKind::Keyword(Keyword::Type),
            TokenKind::Identifier("types".into()),
            TokenKind::Keyword(Keyword::Main),
            TokenKind::Identifier("mains".into()),
            TokenKind::Keyword(Keyword::U8),
            TokenKind::Keyword(Keyword::U128),
            TokenKind::Keyword(Keyword::Usize),
            TokenKind::Identifier("u8x".into()),
            TokenKind::Keyword(Keyword::True),
            TokenKind::EndOfInput,
        ]
    );
}

/// the text, expected and found of the first error of `text`
fn text_and_found(text: &str) -> [Option<String>; 3] {
    let errors = Vec::from(lexed(text));
    let err = errors.into_iter().next().unwrap();
    [err.text(), err.expected(), err.found()].map(shown)
}

#[test]
fn unexpected_character_names_it_in_found() {
    assert_eq!(
        text_and_found("#eval $"),
        [
            Some("unexpected character.".into()),
            Some("TOKEN".into()),
            Some("\"$\"".into())
        ]
    );
}

#[test]
fn end_of_input_inside_a_token() {
    assert_eq!(
        text_and_found("'"),
        [
            Some("unexpected end of input.".into()),
            Some("- CHAR_LIT\n- \"'\"".into()),
            Some("EOI".into())
        ]
    );
}

#[test]
fn every_lexing_error_is_reported() {
    let (tokens, errors): (_, Vec<_>) = lexed("#eval 1 $ 2\n#eval 3 ~ 4").into();
    assert_eq!(errors.len(), 2);
    assert!(!lexed("#eval 1 $ 2").is_ok());
    // each error says how it was corrected
    for err in &errors {
        let recovery = shown(err.recovery());
        assert_eq!(recovery.as_deref(), Some("the character is skipped"));
    }
    // the tokens around the errors are kept
    let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
    assert_eq!(tokens.len(), 7);
    assert_eq!(tokens.last(), Some(&TokenKind::EndOfInput));
}

#[test]
fn number_and_unicode_escapes() {
    assert_eq!(
        tokens(r#"'\065' '\x41' '\o101' '\u{e9}' '\"' '\r' '\t'"#),
        ['A', 'A', 'A', 'é', '"', '\r', '\t']
            .map(TokenKind::Character)
            .into_iter()
            .chain([TokenKind::EndOfInput])
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_number_escape_above_255_is_invalid() {
    for text in [r"'\256'", r"'\o400'"] {
        let (messages, _) = only_error(text);
        assert_eq!(
            messages[0].as_deref(),
            Some("invalid escape character."),
            "{text}"
        );
    }
}

#[test]
fn character_errors_their_note() {
    // the escapes of what was written, none for an empty character
    let [_, expected, found] = text_and_found("'''");
    assert_eq!(
        expected.as_deref(),
        Some("- \"\\'\"\n- \"\\n\"\n- \"\\r\"\n- \"\\t\"")
    );
    assert_eq!(found, None);
    assert_eq!(text_and_found("''")[1..], [None, None]);
}

#[test]
fn an_error_spans_what_it_covers() {
    for (text, start, end) in [("#eval $", 6, 7), ("#eval 0x", 6, 8)] {
        let errors = Vec::from(lexed(text));
        let span = errors[0].span();
        assert_eq!((span.start(), span.end()), (start, end), "{text}");
    }
}

#[test]
fn a_suffix_is_the_type_of_a_number() {
    use ir::builtin::Unsigned;
    for (text, value, suffix) in [
        ("42u8", 42u32, Unsigned::U8),
        ("300u16", 300, Unsigned::U16),
        ("0xffu32", 255, Unsigned::U32),
        ("0b101u64", 5, Unsigned::U64),
        ("0o17u128", 15, Unsigned::U128),
        ("1_000usize", 1000, Unsigned::Usize),
    ] {
        assert_eq!(
            tokens(text)[0],
            TokenKind::Number(Number {
                value: value.into(),
                suffix: Some(suffix.into()),
                text: text.into(),
            }),
            "{text}"
        );
    }
    // another letter is still an invalid digit, and a suffix has digits
    assert_eq!(tokens("42")[0], number(42, "42"));
    assert_eq!(Vec::from(lexed("42i")).len(), 1);
    assert_eq!(Vec::from(lexed("0xu8")).len(), 1);
}

#[test]
fn a_number_above_its_suffix_is_read_as_written() {
    use ir::builtin::Unsigned;
    // `lowering` checks that it fits its suffix
    let tokens = tokens("256u8");
    assert!(matches!(&tokens[0], TokenKind::Number(n)
        if n.value == BigUint::from(256u16) && n.suffix == Some(Unsigned::U8.into())));
    assert!(Vec::from(lexed("256u8")).is_empty());
}

#[test]
fn a_number_has_no_largest_value() {
    let big = "340282366920938463463374607431768211456";
    assert!(Vec::from(lexed(big)).is_empty());
    assert_eq!(
        tokens(big)[0],
        TokenKind::Number(Number {
            value: big.parse().unwrap(),
            suffix: None,
            text: big.into()
        })
    );
}

#[test]
fn a_number_is_read_whole() {
    for (text, expected) in [
        ("255", 255u128),
        ("0xFFFF", 65535),
        ("18446744073709551616", 18446744073709551616),
    ] {
        assert!(
            matches!(&tokens(text)[0], TokenKind::Number(n) if n.value == BigUint::from(expected)),
            "{text}"
        );
    }
}

/// the decimal token of `text`, the value of its digits without `_` nor
/// suffix `value`
fn decimal(text: &str, value: &str, suffix: Option<ir::builtin::Float>) -> TokenKind {
    TokenKind::Decimal(ir::token::Decimal {
        value: value.parse().unwrap(),
        suffix,
        text: text.into(),
    })
}

#[test]
fn a_number_with_a_point_is_a_decimal_with_its_exact_value() {
    use ir::builtin::Float;
    for (text, value, suffix) in [
        ("1.5", "1.5", None),
        ("1.", "1", None),
        ("1.e3", "1000", None),
        ("1.f32", "1", Some(Float::F32)),
        ("0.5", "0.5", None),
        ("1_000.25", "1000.25", None),
        ("1.5e3", "1500", None),
        ("1.5E3", "1500", None),
        ("1.5e-3", "0.0015", None),
        ("2.0e1_0", "20000000000", None),
        ("1.5f32", "1.5", Some(Float::F32)),
        ("1.5e-3f64", "0.0015", Some(Float::F64)),
        // the zeros written are kept in the value, not in its meaning
        ("1.50", "1.5", None),
    ] {
        assert_eq!(
            tokens(text),
            [decimal(text, value, suffix), TokenKind::EndOfInput],
            "{text}"
        );
    }
}

#[test]
fn a_point_needs_a_digit_before_it_and_no_base_prefix() {
    // `.5` is an unexpected character then a number; a base prefix has no point;
    // `1_.5` is the number `1_` in error, then a point and a number
    for text in [".5", "0x1.5", "0b1.1", "1_.5"] {
        assert!(!Vec::from(lexed(text)).is_empty(), "{text}");
    }
}

#[test]
fn a_decimal_with_an_invalid_character_is_one_error_and_one_token() {
    // the exponent without digit is reported on its `e`
    for (text, at) in [
        ("1.5x", (3, 4)),
        ("1.x", (2, 3)),
        ("1.5_", (3, 4)),
        ("1.5e", (3, 4)),
        ("1.5e2x", (5, 6)),
        ("1.5f16", (3, 4)),
        ("1.5f32x", (6, 7)),
        ("1.5f32_", (6, 7)),
    ] {
        let (messages, tokens) = only_error(text);
        assert_eq!(
            messages[0].as_deref(),
            Some("invalid decimal digit."),
            "{text}"
        );
        let errors = Vec::from(lexed(text));
        let span = errors[0].span();
        assert_eq!((span.start(), span.end()), at, "{text}");
        let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
        assert!(matches!(tokens[0], TokenKind::Decimal(_)), "{text}");
    }
}

#[test]
fn the_floating_point_types_are_keywords() {
    use ir::token::Keyword;
    assert_eq!(
        tokens("f32 f64 f32x"),
        [
            TokenKind::Keyword(Keyword::F32),
            TokenKind::Keyword(Keyword::F64),
            TokenKind::Identifier("f32x".into()),
            TokenKind::EndOfInput
        ]
    );
}

#[test]
fn an_exponent_without_digit_is_not_part_of_the_decimal() {
    // `1.5e` is reported on its `e`
    let (tokens, errors): (TokenStream, Vec<_>) = lexed("1.5e-3").into();
    assert!(errors.is_empty());
    assert_eq!(
        tokens.into_iter().next().unwrap().value,
        decimal("1.5e-3", "0.0015", None)
    );
    let (tokens, errors): (TokenStream, Vec<_>) = lexed("1.5e").into();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        tokens.into_iter().next().unwrap().value,
        decimal("1.5e", "1.5", None)
    );
}

#[test]
fn an_exponent_has_no_plus_sign() {
    // `1.5e+3` is `1.5e` in error, then `+` and `3`
    let errors = Vec::from(lexed("1.5e+3"));
    assert!(!errors.is_empty());
}

#[test]
fn an_exponent_above_64_bits_is_one_error_and_the_decimal_is_read_as_0() {
    let text = "1.5e99999999999999999999";
    let (messages, tokens) = only_error(text);
    assert_eq!(
        messages,
        [
            Some("exponent too large.".into()),
            Some("the number is read as 0".into()),
            Some("write an exponent below 9 223 372 036 854 775 808".into()),
        ]
    );
    let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
    assert_eq!(tokens[0], decimal(text, "0", None));
    // the largest exponents are read
    assert!(Vec::from(lexed("1.e9223372036854775807")).is_empty());
}
