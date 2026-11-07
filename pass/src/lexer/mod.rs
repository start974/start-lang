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
    use ir::token::{DocComment, Operator, TokenKind, Trivia};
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

    #[test]
    fn invalid_escape_is_one_error_and_keeps_the_character() {
        for text in ["'\\300'", "'\\u{D800}'"] {
            let lexed = Partial::from(Lexer::new(Settings::builder().build()).run(text));
            assert_eq!(lexed.errors.len(), 1, "{text}");
            let err = lexed.errors.into_iter().next().unwrap();
            let theme = MessageTheme::default();
            let text_of = |msg: Option<&errors::Message>| msg.map(|msg| msg.make_string(&theme));
            assert_eq!(
                text_of(err.text()).as_deref(),
                Some("invalid escape character.")
            );
            assert_eq!(
                text_of(err.recovery()).as_deref(),
                Some("the escape is replaced by '\u{FFFD}'")
            );
            let tokens: Vec<_> = lexed.value.into_iter().map(|token| token.value).collect();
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
