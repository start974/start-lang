//! What an error expected and found, written with the names of
//! `doc/reference/grammar.md`: a rule in lowercase, a token in uppercase, a
//! fixed token as its text in quotes, the end of the source `EOI`.

use chumsky::error::RichPattern;
use errors::Message;
use std::fmt::Display;

/// the end of the source, in the grammar
pub(crate) const EOI: &str = "EOI";

/// every pattern expected; a label is already a name of the grammar
pub(crate) fn expected<'a, 'src, T>(
    patterns: impl IntoIterator<Item = &'a RichPattern<'src, T>>,
) -> Message
where
    T: Display + 'src,
    'src: 'a,
{
    let expected: Vec<_> = patterns
        .into_iter()
        .map(|pattern| match pattern {
            RichPattern::Label(label) => Message::text(label).important(),
            RichPattern::EndOfInput => Message::text(EOI).important(),
            RichPattern::Token(token) => Message::quoted(&**token).important(),
            RichPattern::Identifier(text) => Message::quoted(text).important(),
            RichPattern::Any | RichPattern::SomethingElse => Message::text("<ANY>").important(),
            pattern => Message::quoted(pattern.to_string()).important(),
        })
        .collect();
    Message::intersperse(expected, Message::text(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use errors::printer::{ErrorPrinter as _, Part, Plain};

    #[test]
    fn each_pattern_with_its_grammar_name() {
        let patterns: [RichPattern<'_, char>; 5] = [
            RichPattern::Label("expression".into()),
            RichPattern::Token(':'.into()),
            RichPattern::Identifier("def".into()),
            RichPattern::Any,
            RichPattern::EndOfInput,
        ];
        assert_eq!(
            Plain.message(&expected(&patterns), Part::Text),
            r#"expression, ":", "def", <ANY>, EOI"#
        );
    }
}
