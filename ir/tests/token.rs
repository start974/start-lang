//! `Token`: its trivia, its printing

use ir::location::Span;
use ir::token::printer::{Ann, Printer};
use ir::token::{Comment, DocComment, Token, TokenKind, Trivia};
use std::fmt;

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
    token.set_leading(vec![Trivia::BlankLines]);
    assert_eq!(token.trailing(), std::slice::from_ref(&comment));
    assert_eq!(token.take_leading(), [Trivia::BlankLines]);
    assert_eq!(token.take_trailing(), [comment]);
    assert_eq!((token.leading(), token.trailing()), (&[][..], &[][..]));
}

/// no look, at width 80
struct Plain;

impl Printer<Ann> for Plain {
    fn width(&self) -> usize {
        80
    }

    fn write(&self, _: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        out.write_str(text)
    }
}

fn printed(kind: TokenKind) -> String {
    Plain.to_string(&Token::builder(kind, Span::default()).build())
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
    assert_eq!(Plain.to_string(&token), "(** doc *)\nIDENTIFIER(a)");
}
