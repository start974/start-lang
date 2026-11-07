//! Source → tokens: the whole source at once, up to `EndOfInput`.

mod settings;
pub use settings::{Settings, SettingsBuilder};
pub mod error;
pub mod lexing;

use crate::{CheckedResult, Partial, Pass};
use ir::token::TokenStream;

pub use lexing::lexer;

pub type ErrorChumsky<'src> = chumsky::error::Rich<'src, char>;

/// lexer of one source
#[derive(Debug, Default, Clone, Copy)]
pub struct Lexer {
    /// what it is set with
    settings: Settings,
}

impl Pass for Lexer {
    type Settings = Settings;
    type Input = str;
    type Output = TokenStream;

    fn new(settings: Settings) -> Self {
        Self { settings }
    }

    fn settings(&self) -> &Settings {
        &self.settings
    }

    /// lex the whole text: the tokens it could read, and every lexing error
    fn run(&mut self, text: &str) -> CheckedResult<TokenStream> {
        use chumsky::Parser as _;
        let (tokens, errs) = lexer(self.settings.offset).parse(text).into_output_errors();
        Partial::ok(TokenStream::from(tokens.unwrap_or_default()))
            .with_errors(
                errs.iter()
                    .map(|err| error::error_lexing(err, self.settings.offset)),
            )
            .check_debug(self.settings.debug)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Settings as _, SettingsBuilder as _};
    use ir::location::Spanned as _;
    use ir::token::{Comment, DocComment, Operator, Token, TokenKind, Trivia};
    use pp::MessageTheme;

    fn tokens(text: &str) -> Vec<TokenKind> {
        Lexer::new(Settings::builder().build())
            .run(text)
            .unwrap_or_else(|_| panic!("lexing error in {text}"))
            .into_inner()
            .into_iter()
            .map(|token| token.value)
            .collect()
    }

    #[test]
    fn keeps_its_settings() {
        let settings = Settings::builder().offset(3).debug(true).build();
        let lexer = Lexer::new(settings);
        assert_eq!(lexer.settings().offset, 3);
        assert!(lexer.settings().debug);
    }

    #[test]
    fn whole_source_up_to_end_of_input() {
        let tokens = tokens("Eval 1.\nEval 2.  (* end *)\n");
        assert_eq!(tokens.len(), 7);
        assert_eq!(tokens[2], TokenKind::Operator(Operator::Dot));
        assert_eq!(tokens[5], TokenKind::Operator(Operator::Dot));
        assert_eq!(tokens[6], TokenKind::EndOfInput);
    }

    /// the trivia before the first token of `text`
    fn leading(text: &str) -> Vec<Trivia> {
        Lexer::new(Settings::builder().build())
            .run(text)
            .unwrap_or_else(|_| panic!("lexing error in {text}"))
            .into_inner()
            .into_iter()
            .next()
            .unwrap()
            .leading
    }

    #[test]
    fn documentation_stuck_to_the_definition() {
        assert_eq!(
            leading("(** doc of a *)\nDef a := 1."),
            vec![DocComment::from("doc of a").into()]
        );
    }

    #[test]
    fn documentation_separated_by_a_blank_line() {
        // the module documentation: the blank line after it is kept
        assert_eq!(
            leading("(** module *)\n\n(** doc of a *)\nDef a := 1."),
            vec![
                DocComment::from("module").into(),
                Trivia::BlankLines,
                DocComment::from("doc of a").into(),
            ]
        );
    }

    #[test]
    fn blank_line_with_spaces() {
        assert_eq!(
            leading("(** module *)\n  \t\nDef a := 1."),
            vec![DocComment::from("module").into(), Trivia::BlankLines]
        );
    }

    #[test]
    fn offset_moves_the_spans() {
        let tokens = Lexer::new(Settings::builder().offset(10).build())
            .run("Eval 1.")
            .ok()
            .unwrap();
        assert_eq!(tokens.iter().next().unwrap().span().start(), 10);
    }

    /// the text, recovery and help of the only error of `text`, and its tokens
    fn only_error(text: &str) -> ([Option<String>; 3], Vec<Token<TokenKind>>) {
        let lexed = Partial::from(Lexer::new(Settings::builder().build()).run(text));
        assert_eq!(lexed.errors.len(), 1, "{text}");
        let err = lexed.errors.into_iter().next().unwrap();
        let theme = MessageTheme::default();
        let show = |msg: Option<&errors::Message>| msg.map(|msg| msg.make_string(&theme));
        (
            [show(err.text()), show(err.recovery()), show(err.help())],
            lexed.value.into_iter().collect(),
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
                    Some("write a valid escape".into()),
                ]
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
        let (messages, tokens) = only_error("Eval 1 (* abc");
        assert_eq!(
            messages,
            [
                Some("comment not closed.".into()),
                Some("the comment ends at the end of the file".into()),
                Some("close it with \"*)\"".into()),
            ]
        );
        let end = tokens.last().unwrap();
        assert_eq!(end.value, TokenKind::EndOfInput);
        assert_eq!(end.leading, vec![Comment::from(" abc").into()]);
    }

    #[test]
    fn comments_nest() {
        assert_eq!(
            leading("(* a (* b *) c *) Def"),
            vec![Comment::from(" a (* b *) c ").into()]
        );
        assert_eq!(
            leading("(** a (* b *) *) Def"),
            vec![DocComment::from(" a (* b *) ").into()]
        );
    }

    #[test]
    fn empty_comment() {
        assert_eq!(leading("(**) Def"), vec![Comment::from("").into()]);
        assert_eq!(leading("(***) Def"), vec![DocComment::from("").into()]);
    }

    #[test]
    fn nested_comment_not_closed_is_one_error() {
        let (messages, tokens) = only_error("(* a (* b *)");
        assert_eq!(messages[0].as_deref(), Some("comment not closed."));
        assert_eq!(
            tokens.last().unwrap().leading,
            vec![Comment::from(" a (* b *)").into()]
        );
    }

    #[test]
    fn base_prefix_without_digit_is_read_as_zero() {
        for (text, rest) in [("0x", None), ("0o9", Some(9u8)), ("0b2", Some(2))] {
            let (messages, tokens) = only_error(text);
            assert_eq!(
                messages,
                [
                    Some("number without digit.".into()),
                    Some("the number is read as 0".into()),
                    Some("write at least one digit of its base after the prefix".into()),
                ],
                "{text}"
            );
            let mut expected = vec![TokenKind::Number(0u8.into())];
            expected.extend(rest.map(|n| TokenKind::Number(n.into())));
            expected.push(TokenKind::EndOfInput);
            let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
            assert_eq!(tokens, expected, "{text}");
        }
    }

    #[test]
    fn end_of_input_inside_a_token() {
        let (messages, _) = only_error("'");
        assert_eq!(
            messages[0].as_deref(),
            Some("Lexer unexpected end of input.")
        );
    }

    #[test]
    fn every_lexing_error_is_reported() {
        let lexed =
            Partial::from(Lexer::new(Settings::builder().build()).run("Eval 1 # 2.\nEval 3 ~ 4."));
        assert_eq!(lexed.errors.len(), 2);
        // each error says how it was corrected
        for err in &lexed.errors {
            let recovery = err
                .recovery()
                .map(|msg| msg.make_string(&MessageTheme::default()));
            assert_eq!(recovery.as_deref(), Some("the character is skipped"));
        }
        // the tokens around the errors are kept
        let tokens: Vec<_> = lexed.value.into_iter().map(|token| token.value).collect();
        assert_eq!(tokens.len(), 9);
        assert_eq!(tokens.last(), Some(&TokenKind::EndOfInput));
    }
}
