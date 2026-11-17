//! Source → tokens: the whole source at once, up to `EndOfInput`.

mod base;
mod error;
mod lexer;

use errors::Partial;
use ir::location::{FileKind, SourceId};
use ir::token::TokenStream;

use lexer::lexer;

type ErrorChumsky<'src> = chumsky::error::Rich<'src, char>;

/// source → tokens: `text.lex(source, kind)`
pub trait Lexing {
    /// lex the whole text of `source`, of `kind`: the tokens it could read,
    /// the characters in error skipped, and every lexing error
    fn lex(&self, source: SourceId, kind: FileKind) -> Partial<TokenStream>;
}

impl Lexing for str {
    fn lex(&self, source: SourceId, kind: FileKind) -> Partial<TokenStream> {
        use chumsky::Parser as _;
        let (tokens, errs) = lexer().parse(self).into_output_errors();
        let errors = errs.iter().map(|err| error::error_lexing(err, self));
        Partial::ok(TokenStream::new(source, kind, tokens.unwrap_or_default())).with_errors(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use errors::printer::{ErrorPrinter as _, Part, Plain};
    use ir::location::Spanned as _;
    use ir::token::{Comment, DocComment, Number, Operator, Token, TokenKind, Trivia};

    fn tokens(text: &str) -> Vec<TokenKind> {
        text.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
            .into_result()
            .unwrap_or_else(|_| panic!("lexing error in {text}"))
            .into_iter()
            .map(|token| token.value)
            .collect()
    }

    #[test]
    fn whole_source_up_to_end_of_input() {
        let tokens = tokens("#eval 1.\n#eval 2.  (* end *)\n");
        assert_eq!(tokens.len(), 7);
        assert_eq!(tokens[2], TokenKind::Operator(Operator::Dot));
        assert_eq!(tokens[5], TokenKind::Operator(Operator::Dot));
        assert_eq!(tokens[6], TokenKind::EndOfInput);
    }

    /// the trivia before the first token of `text`
    fn leading(text: &str) -> Vec<Trivia> {
        text.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
            .into_result()
            .unwrap_or_else(|_| panic!("lexing error in {text}"))
            .into_iter()
            .next()
            .unwrap()
            .take_leading()
    }

    #[test]
    fn documentation_stuck_to_the_definition() {
        assert_eq!(
            leading("(** doc of a *)\ndef a := 1."),
            vec![DocComment::from(" doc of a ").into()]
        );
    }

    #[test]
    fn documentation_separated_by_a_blank_line() {
        // the module documentation: the blank line after it is kept
        assert_eq!(
            leading("(** module *)\n\n(** doc of a *)\ndef a := 1."),
            vec![
                DocComment::from(" module ").into(),
                Trivia::BlankLines,
                DocComment::from(" doc of a ").into(),
            ]
        );
    }

    #[test]
    fn blank_line_with_spaces() {
        assert_eq!(
            leading("(** module *)\n  \t\ndef a := 1."),
            vec![DocComment::from(" module ").into(), Trivia::BlankLines]
        );
    }

    /// the tokens of `text`, up to `EndOfInput`
    fn lex(text: &str) -> Vec<Token<TokenKind>> {
        text.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
            .into_result()
            .unwrap_or_else(|_| panic!("lexing error in {text}"))
            .into_iter()
            .collect()
    }

    #[test]
    fn comments_after_a_dot_on_its_line_are_its_own() {
        // `def a := 1 .` then `def`: the doc documents nothing after the dot
        let tokens = lex("def a := 1. (** d *) (* c *)\ndef b := 2.");
        assert_eq!(
            tokens[4].trailing(),
            vec![DocComment::from(" d ").into(), Comment::from(" c ").into()]
        );
        assert!(tokens[5].leading().is_empty());
    }

    #[test]
    fn comments_after_other_tokens_go_before_the_next() {
        // after `#eval`: before `1`; on the line after the dot: before `def`
        let tokens = lex("#eval (* x *) 1.\n(* c *) def b := 2.");
        assert!(tokens.iter().all(|token| token.trailing().is_empty()));
        assert_eq!(tokens[1].leading(), vec![Comment::from(" x ").into()]);
        assert_eq!(tokens[3].leading(), vec![Comment::from(" c ").into()]);
    }

    #[test]
    fn tokens_keep_their_source() {
        let tokens = "#eval 1."
            .lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
            .into_result()
            .ok()
            .unwrap();
        assert_eq!(tokens.source(), &SourceId::File("test.snbx".into()));
    }

    #[test]
    fn spans_are_positions_in_the_source() {
        let tokens = "  #eval 1."
            .lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
            .into_result()
            .ok()
            .unwrap();
        assert_eq!(tokens.iter().next().unwrap().span().start(), 2);
    }

    /// the text, recovery and help of the only error of `text`, and its tokens
    fn only_error(text: &str) -> ([Option<String>; 3], Vec<Token<TokenKind>>) {
        let Partial {
            value: tokens,
            errors,
        } = text.lex(SourceId::File("test.snbx".into()), FileKind::Sandbox);
        assert_eq!(errors.len(), 1, "{text}");
        let err = errors.into_iter().next().unwrap();
        let printer = Plain;
        let show = |msg: Option<&errors::Message>| msg.map(|msg| printer.message(msg, Part::Text));
        (
            [show(err.text()), show(err.recovery()), show(err.help())],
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
                Some(concat!(
                    r#""\\", "\"", "\'", "\n", "\r", "\t", "\" DIGIT{3}, "#,
                    r#""\x" DIGIT_HEX{2}, "\o" DIGIT_OCT{3}, "\u{" DIGIT_HEX+ "}""#
                ))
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
            text: text.into(),
        })
    }

    #[test]
    fn base_prefix_without_digit_is_read_as_zero() {
        for (text, base, digits) in [
            ("0x", "hexadecimal", r#""0"…"9", "a"…"f", "A"…"F""#),
            ("0o", "octal", r#""0"…"7""#),
            ("0b", "binary", r#""0", "1""#),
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
            ("~", 201, "Unexpected character"),
            ("#evl", 202, "Unknown command"),
            ("(* a", 203, "Comment not closed"),
            ("0x", 204, "Number without digit"),
            ("0b12", 205, "Invalid digit"),
            (r"'\q'", 206, "Invalid escape"),
            ("'''", 207, "Unescaped character"),
            ("''", 208, "Empty character"),
        ] {
            let errors = text
                .lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
                .errors;
            let err = errors.into_iter().next().expect("an error");
            let header = Plain.message(err.header(), Part::Head);
            assert_eq!((err.code(), header.as_str()), (code, title), "{text}");
        }
    }

    #[test]
    fn a_command_is_one_token() {
        use ir::token::Command;
        assert_eq!(
            tokens("#eval eval"),
            vec![
                TokenKind::Command(Command::Eval),
                // without `#`, a name
                TokenKind::Identifier("eval".into()),
                TokenKind::EndOfInput,
            ]
        );
    }

    #[test]
    fn an_unknown_command_is_one_error_and_skipped() {
        let (messages, tokens) = only_error("(* c *) #evl 1.");
        assert_eq!(
            messages,
            [
                Some("unknown command.".into()),
                Some("the command is skipped".into()),
                Some("write one of the commands of the note".into()),
            ]
        );
        // the commands available, in the note
        let [_, expected, _] = text_and_found("#evl 1.");
        assert_eq!(expected.as_deref(), Some(r##""#eval", "#check", "#help""##));
        // its comment goes to the next token
        let one = Number {
            value: 1u8.into(),
            text: "1".into(),
        };
        assert_eq!(tokens[0].value, TokenKind::Number(one));
        assert_eq!(tokens[0].leading(), vec![Comment::from(" c ").into()]);
    }

    #[test]
    fn a_dollar_is_an_unexpected_character() {
        let (messages, _) = only_error("$ 1.");
        assert_eq!(messages[0], Some("unexpected character.".into()));
    }

    #[test]
    fn a_hash_without_its_name_is_an_unknown_command() {
        // the space ends the token: `eval` alone is a name
        let (messages, tokens) = only_error("# eval");
        assert_eq!(messages[0], Some("unknown command.".into()));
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
                TokenKind::Number(n) => Some((u32::try_from(n.value).unwrap(), n.text)),
                _ => None,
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
            tokens("def def' type types nat true"),
            [
                TokenKind::Keyword(Keyword::Def),
                TokenKind::Identifier("def'".into()),
                TokenKind::Keyword(Keyword::Type),
                TokenKind::Identifier("types".into()),
                TokenKind::Keyword(Keyword::Nat),
                TokenKind::Keyword(Keyword::True),
                TokenKind::EndOfInput,
            ]
        );
    }

    /// the text, expected and found of the first error of `text`
    fn text_and_found(text: &str) -> [Option<String>; 3] {
        let errors = text
            .lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
            .errors;
        let err = errors.into_iter().next().unwrap();
        let printer = Plain;
        [err.text(), err.expected(), err.found()]
            .map(|msg| msg.map(|msg| printer.message(msg, Part::Text)))
    }

    #[test]
    fn unexpected_character_names_it_in_found() {
        assert_eq!(
            text_and_found("#eval $."),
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
                Some("CHAR_LIT, \"'\"".into()),
                Some("EOI".into())
            ]
        );
    }

    #[test]
    fn every_lexing_error_is_reported() {
        let Partial {
            value: tokens,
            errors,
        } = "#eval 1 $ 2.\n#eval 3 ~ 4.".lex(SourceId::File("test.snbx".into()), FileKind::Sandbox);
        assert_eq!(errors.len(), 2);
        assert!(
            !"#eval 1 $ 2."
                .lex(SourceId::File("test.snbx".into()), FileKind::Sandbox)
                .is_ok()
        );
        // each error says how it was corrected
        for err in &errors {
            let recovery = err.recovery().map(|msg| Plain.message(msg, Part::Text));
            assert_eq!(recovery.as_deref(), Some("the character is skipped"));
        }
        // the tokens around the errors are kept
        let tokens: Vec<_> = tokens.into_iter().map(|token| token.value).collect();
        assert_eq!(tokens.len(), 9);
        assert_eq!(tokens.last(), Some(&TokenKind::EndOfInput));
    }
}
