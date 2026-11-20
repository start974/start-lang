//! Printing of the tokens: one per line, its kind and its value
//! (`IDENTIFIER(a)`), with the comments and blank lines written around it.
//! Each piece is annotated with what it is (`Ann`); a `Printer` lays it out
//! and gives each annotation its look.

use crate::token::{Comment, DocComment, Token, TokenKind, TokenStream, Trivia};
use pretty::RcDoc;

pub use crate::printer::{Pretty, Printer};

/// what a piece of the tokens is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    /// `IDENTIFIER`, `KEYWORD`, `COMMAND`, `NUMBER`, `CHAR`, `OPERATOR`, `END_OF_INPUT`, and the
    /// parentheses around the value
    Kind,
    Identifier,
    Number,
    Character,
    Operator,
    /// `(* … *)`, the delimiters too
    Comment,
    /// `(** … *)`, the delimiters too
    Documentation,
}

pub type Doc<'a> = pretty::RcDoc<'a, Ann>;

/// `text` annotated by `ann`
fn text<'a>(text: impl Into<std::borrow::Cow<'a, str>>, ann: Ann) -> Doc<'a> {
    Doc::text(text).annotate(ann)
}

/// `c` between quotes, escaped
pub fn character(c: char) -> String {
    match c {
        '\'' => "'\\''".to_string(),
        '\\' => "'\\\\'".to_string(),
        '\n' => "'\\n'".to_string(),
        '\r' => "'\\r'".to_string(),
        '\t' => "'\\t'".to_string(),
        _ => format!("'{c}'"),
    }
}

/// `open` the text as written `*)`, annotated by `ann`; a line of the text on
/// a line of its own (shared with `pir`)
pub(crate) fn comment<'a, A>(open: &'static str, content: &'a str, ann: A) -> RcDoc<'a, A>
where
    A: Copy,
{
    RcDoc::text(open)
        .append(RcDoc::intersperse(
            content.split('\n').map(RcDoc::text),
            RcDoc::hardline(),
        ))
        .append(RcDoc::text("*)"))
        .annotate(ann)
}

/// a documentation: as written, or its markdown with a space after `(**` and
/// before `*)` (`(***)` when empty); annotated by `ann` (shared with `pir`)
pub(crate) fn documentation<A>(doc: &DocComment, ann: A) -> RcDoc<'_, A>
where
    A: Copy,
{
    match doc {
        DocComment::Raw(content) => comment("(**", content, ann),
        DocComment::Markdown(md) if md.is_empty() => RcDoc::text("(***)").annotate(ann),
        DocComment::Markdown(md) => RcDoc::text("(** ")
            .append(RcDoc::intersperse(
                md.lines().into_iter().map(RcDoc::text),
                RcDoc::hardline(),
            ))
            .append(RcDoc::text(" *)"))
            .annotate(ann),
    }
}

impl Pretty for Comment {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        comment("(*", &self.0, Ann::Comment)
    }
}

impl Pretty for DocComment {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        documentation(self, Ann::Documentation)
    }
}

/// a comment or a documentation comment; blank lines are nothing
impl Pretty for Trivia {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Trivia::Comment(comment) => comment.pretty(),
            Trivia::DocComment(documentation) => documentation.pretty(),
            Trivia::BlankLines => Doc::nil(),
        }
    }
}

/// the kind, its value between parentheses
impl Pretty for TokenKind {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let (kind, value) = match self {
            TokenKind::Identifier(s) => ("IDENTIFIER", text(s.as_str(), Ann::Identifier)),
            TokenKind::Keyword(keyword) => ("KEYWORD", text(keyword.name(), Ann::Identifier)),
            TokenKind::Command(command) => ("COMMAND", text(command.to_string(), Ann::Identifier)),
            TokenKind::Number(n) => ("NUMBER", text(n.text.as_str(), Ann::Number)),
            TokenKind::Character(c) => ("CHAR", text(character(*c), Ann::Character)),
            TokenKind::Colon | TokenKind::EqDef | TokenKind::LParen | TokenKind::RParen => {
                return text(format!("\"{self}\""), Ann::Operator);
            }
            TokenKind::EndOfInput => return text("END_OF_INPUT", Ann::Kind),
        };
        text(kind, Ann::Kind)
            .append(text("(", Ann::Kind))
            .append(value)
            .append(text(")", Ann::Kind))
            .group()
    }
}

/// the comments and blank lines before, the kind, the comments after
impl Pretty for Token<TokenKind> {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        let mut last_is_comment = false;
        let mut doc = Doc::nil();
        for item in self.leading() {
            if last_is_comment {
                doc = doc.append(Doc::hardline());
            }
            doc = match item {
                Trivia::BlankLines => doc.append(Doc::hardline()),
                comment => doc.append(comment.pretty()),
            };
            last_is_comment = !matches!(item, Trivia::BlankLines);
        }
        doc.append(match self.leading().last() {
            Some(Trivia::DocComment(_)) => Doc::hardline(),
            Some(Trivia::Comment(_)) => Doc::line(),
            _ => Doc::nil(),
        })
        .append(self.value.pretty())
        .append(self.trailing().iter().fold(Doc::nil(), |doc, item| {
            doc.append(Doc::space()).append(item.pretty())
        }))
    }
}

/// one token per line
impl Pretty for TokenStream {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        Doc::intersperse(self.iter().map(Pretty::pretty), Doc::hardline()).group()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sir::Documentation;

    fn printed(doc: RcDoc<'_, ()>) -> String {
        doc.pretty(80).to_string()
    }

    #[test]
    fn comment_each_line_of_its_text_on_a_line() {
        assert_eq!(printed(comment("(*", " a\n b ", ())), "(* a\n b *)");
    }

    #[test]
    fn documentation_raw_as_written() {
        assert_eq!(
            printed(documentation(&DocComment::from(" d "), ())),
            "(** d *)"
        );
    }

    #[test]
    fn documentation_markdown_spaced_empty_closed() {
        let md = |lines: &[&str]| {
            let lines = lines
                .iter()
                .map(|line| line.to_string())
                .collect::<Vec<_>>();
            DocComment::Markdown(Documentation::from(lines))
        };
        assert_eq!(printed(documentation(&md(&[]), ())), "(***)");
        assert_eq!(printed(documentation(&md(&["a"]), ())), "(** a *)");
    }
}
