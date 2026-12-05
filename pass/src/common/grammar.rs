//! What an error expected and found, written with the names of
//! `doc/reference/grammar.md`: a rule in lowercase, a token in uppercase, a
//! fixed token as its text in quotes, the end of the source `EOI`.

use chumsky::error::RichPattern;
use diagnostic::Message;
use std::fmt::Display;

// ============================================================================
// Names
// ============================================================================

/// the end of the source, in the grammar
pub(crate) const EOI: &str = "EOI";

// ============================================================================
// Expected
// ============================================================================

/// every pattern expected; a label is already a name of the grammar
pub(crate) fn expected<'a, 'src, T>(
    patterns: impl IntoIterator<Item = &'a RichPattern<'src, T>>,
) -> Message
where
    T: Display + 'src,
    'src: 'a,
{
    Message::items(patterns.into_iter().map(|pattern| match pattern {
        RichPattern::Label(label) => label.to_string(),
        RichPattern::EndOfInput => EOI.to_string(),
        RichPattern::Token(token) => format!("\"{}\"", **token),
        RichPattern::Identifier(text) => format!("\"{text}\""),
        RichPattern::Any | RichPattern::SomethingElse => "<ANY>".to_string(),
        pattern => format!("\"{pattern}\""),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use diagnostic::printer::{ErrorPrinter as _, Part, Plain};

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
            Plain::default().message(&expected(&patterns), Part::Text),
            "- expression\n- \":\"\n- \"def\"\n- <ANY>\n- EOI"
        );
    }
}
