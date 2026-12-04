//! `Token`: its trivia, its printing

use ir::documentation::Documentation;
use ir::location::{FileKind, SourceId, Span, Spanned as _};
use ir::token::printer::{PLAIN, Printer as _};
use ir::token::{
    Comment, DocComment, Keyword, Number, Symbol, Token, TokenKind, TokenStream, Trivia,
};

#[test]
fn trivia_set_and_taken_each_side() {
    let mut token = Token::builder((), Span::new(0, 1)).build();
    let comment: Trivia = Comment::from(" c ").into();
    token.set_trailing(vec![comment.clone()]);
    assert_eq!(
        (token.leading(), token.trailing()),
        (&[][..], &[comment.clone()][..])
    );
    // the leading set, the trailing kept
    token.set_leading(vec![Trivia::BlankLines(1)]);
    assert_eq!(token.trailing(), std::slice::from_ref(&comment));
    assert_eq!(token.take_leading(), [Trivia::BlankLines(1)]);
    assert_eq!(token.take_trailing(), [comment]);
    assert_eq!((token.leading(), token.trailing()), (&[][..], &[][..]));
}

fn printed(kind: TokenKind) -> String {
    PLAIN.string_of(&Token::builder(kind, Span::default()).build())
}

#[test]
fn a_character_between_single_quotes() {
    assert_eq!(printed(TokenKind::Character('c')), "CHAR('c')");
    assert_eq!(printed(TokenKind::Character('\'')), "CHAR('\\'')");
}

#[test]
fn a_documentation_before_its_token() {
    let token = Token::builder(TokenKind::Identifier("a".into()), Span::default())
        .item(DocComment::from(" doc ").into())
        .build();
    assert_eq!(PLAIN.string_of(&token), "(** doc *)\nIDENTIFIER(a)");
}

#[test]
fn trivia_changed_each_side() {
    let token = Token::builder(1, Span::new(0, 1))
        .items([Trivia::BlankLines(1), Comment::from(" a ").into()])
        .trailing(vec![Comment::from(" b ").into()])
        .build();
    let upper = token.map_trivia(|item| match item {
        Trivia::Comment(c) => Comment(c.0.to_uppercase()).into(),
        item @ (Trivia::DocComment(_) | Trivia::BlankLines(_)) => item,
    });
    assert_eq!(
        upper.leading(),
        [Trivia::BlankLines(1), Comment::from(" A ").into()]
    );
    assert_eq!(upper.trailing(), [Comment::from(" B ").into()]);
}

#[test]
fn value_changed_place_and_comments_kept() {
    let token = Token::builder(2, Span::new(3, 4))
        .item(Comment::from(" c ").into())
        .build();
    let other = token.with_value("two");
    assert_eq!(
        (other.value, other.span(), other.leading()),
        ("two", Span::new(3, 4), token.leading())
    );
    let doubled = token.map(|n| n * 2);
    assert_eq!((doubled.value, doubled.to_string()), (4, "4".to_string()));
    assert!(doubled.has_comment());
}

#[test]
fn blank_lines_are_no_comment() {
    // kept as written: the builder drops nothing
    let token = Token::builder((), Span::default())
        .item(Trivia::BlankLines(2))
        .item(Trivia::BlankLines(1))
        .build();
    assert_eq!(
        token.leading(),
        [Trivia::BlankLines(2), Trivia::BlankLines(1)]
    );
    assert!(!token.has_comment());
}

#[test]
fn comment_lines_non_empty_trimmed() {
    assert_eq!(Comment::from("  a \n\n   b  ").lines(), ["a", "b"]);
}

#[test]
fn characters_escaped() {
    let escaped: Vec<_> = ['\\', '\n', '\r', '\t', 'x']
        .iter()
        .map(|c| PLAIN.string_of(c))
        .collect();
    assert_eq!(escaped, ["'\\\\'", "'\\n'", "'\\r'", "'\\t'", "'x'"]);
}

#[test]
fn keywords_commands_and_operators_written_as_in_the_source() {
    let keywords = [
        Keyword::Def,
        Keyword::Type,
        Keyword::Main,
        Keyword::U8,
        Keyword::U16,
        Keyword::U32,
        Keyword::U64,
        Keyword::U128,
        Keyword::Usize,
        Keyword::F32,
        Keyword::F64,
        Keyword::Bool,
        Keyword::Char,
        Keyword::True,
        Keyword::False,
    ]
    .map(|k| k.to_string());
    assert_eq!(
        keywords,
        [
            "def", "type", "main", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64",
            "bool", "char", "true", "false"
        ]
    );
    let commands = Symbol::COMMANDS.map(|c| c.to_string());
    assert_eq!(commands, ["#eval", "#check", "#help"]);
    assert_eq!(
        Symbol::COMMANDS.map(|c| Symbol::command(&c.text()[1..])),
        Symbol::COMMANDS.map(Some)
    );
    assert_eq!(Symbol::command("evl"), None);
    let operators =
        [Symbol::Colon, Symbol::EqDef, Symbol::LParen, Symbol::RParen].map(|op| op.to_string());
    assert_eq!(operators, [":", ":=", "(", ")"]);
}

/// one token of each kind
fn kinds() -> Vec<TokenKind> {
    vec![
        TokenKind::Identifier("a".into()),
        TokenKind::Keyword(Keyword::Def),
        TokenKind::Symbol(Symbol::Eval),
        TokenKind::Number(Number {
            value: 255u8.into(),
            suffix: None,
            text: "0xff".into(),
        }),
        TokenKind::Character('c'),
        TokenKind::Symbol(Symbol::LParen),
        TokenKind::EndOfInput,
    ]
}

#[test]
fn each_kind_displayed_as_written() {
    let shown: Vec<_> = kinds().iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        ["a", "def", "#eval", "0xff", "'c'", "(", "end of input"]
    );
}

#[test]
fn a_stream_one_token_per_line_with_its_comments() {
    let mut tokens: Vec<_> = (0u32..)
        .zip(kinds())
        .map(|(i, kind)| Token::builder(kind, Span::new(i, i + 1)).build())
        .collect();
    tokens[0] = Token::builder(TokenKind::Identifier("a".into()), Span::new(0, 1))
        .items([DocComment::from(" d ").into(), Comment::from(" c ").into()])
        .trailing(vec![Comment::from(" t ").into()])
        .build();
    tokens[1] = Token::builder(TokenKind::Keyword(Keyword::Def), Span::new(1, 2))
        .item(Trivia::BlankLines(1))
        .build();
    let stream = TokenStream::new(SourceId::Unknown, FileKind::Code, tokens);
    assert_eq!(
        PLAIN.string_of(&stream),
        "(** d *)\n(* c *)\nIDENTIFIER(a) (* t *)\n\nKEYWORD(def)\n\"#eval\"\nNUMBER(0xff)\n\
         CHAR('c')\n\"(\"\nEND_OF_INPUT"
    );
    assert_eq!(
        (stream.source(), stream.kind()),
        (&SourceId::Unknown, FileKind::Code)
    );
    assert_eq!(stream.iter().count(), 7);
    assert_eq!(
        (stream.span(), stream.last_span()),
        (Span::new(0, 7), Span::new(6, 7))
    );
    assert_eq!(stream.last_offset(), 7);
    assert_eq!(stream.into_iter().count(), 7);
}

#[test]
fn an_empty_stream_at_zero() {
    let stream = TokenStream::new(SourceId::Unknown, FileKind::Sandbox, Vec::new());
    assert_eq!((stream.span(), stream.last_offset()), (Span::default(), 0));
}

#[test]
fn a_float_type_is_written_as_in_the_source() {
    use ir::builtin::{Float, Type};
    assert_eq!(Float::ALL.map(Float::source_name), ["f32", "f64"]);
    assert_eq!(Type::from(Float::F64).source_name(), "f64");
}

#[test]
fn a_decimal_is_shown_as_written() {
    use ir::builtin::Float;
    use ir::token::{Decimal, TokenKind};
    let kind = TokenKind::Decimal(Decimal {
        value: "10.5e-3".parse().unwrap(),
        suffix: Some(Float::F32),
        text: "1_0.5e-3f32".to_string(),
    });
    assert_eq!(kind.to_string(), "1_0.5e-3f32");
    let ir::token::TokenKind::Decimal(decimal) = kind else {
        panic!("a decimal")
    };
    assert_eq!(decimal.to_string(), "1_0.5e-3f32");
}

#[test]
fn a_comment_each_line_of_its_text_on_a_line() {
    assert_eq!(PLAIN.string_of(&Comment::from(" a\n b ")), "(* a\n b *)");
}

#[test]
fn a_documentation_raw_as_written() {
    assert_eq!(PLAIN.string_of(&DocComment::from(" d ")), "(** d *)");
}

#[test]
fn a_documentation_markdown_spaced_empty_closed() {
    let md = |lines: &[&str]| {
        let lines = lines
            .iter()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();
        DocComment::Markdown(Documentation::from(lines))
    };
    assert_eq!(PLAIN.string_of(&md(&[])), "(***)");
    assert_eq!(PLAIN.string_of(&md(&["a"])), "(** a *)");
}
