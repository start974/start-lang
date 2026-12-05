//! Tokens: a value of the source, its span and the trivia written before it
//! (comments, blank lines). The lexer makes `Token<TokenKind>`s, pir keeps a
//! `Token<…>` for every part of the source (keywords, symbols, queries, names).

use crate::location::{FileKind, SourceId, Span, Spanned};
use crate::printer::{
    AnnotateCharacter, AnnotateComment, AnnotateDocumentation, AnnotateIdentifier, AnnotateKeyword,
    AnnotateKind, AnnotateNumber, AnnotateSymbol, DocBuilder, Pretty,
};
use pretty::RcDoc;

mod around;
mod keyword;
mod kind;
mod numeral;
pub mod printer;
mod query;
mod symbol;
mod trivia;

use around::Around;
pub use keyword::Keyword;
pub use kind::TokenKind;
pub use numeral::{Decimal, Number, Numeral};
pub use query::Query;
pub use symbol::Symbol;
pub use trivia::{Comment, DocComment, Trivia};

// ============================================================================
// Token
// ============================================================================

/// a value of the source, its span, and the trivia around it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<T> {
    pub value: T,
    pub span: Span,
    /// none for most tokens: allocated only when something is written
    /// around it
    trivia: Option<Box<Around>>,
}

impl<T> Token<T> {
    /// a `Token` of `value` at `span`, with nothing before yet
    pub fn builder(value: T, span: Span) -> TokenBuilder<T> {
        TokenBuilder {
            leading: Vec::new(),
            value,
            span,
            trailing: Vec::new(),
        }
    }

    /// trivia written before, in order
    pub fn leading(&self) -> &[Trivia] {
        self.trivia.as_ref().map_or(&[], |around| &around.leading)
    }

    /// comments written after it on its line, in order
    pub fn trailing(&self) -> &[Trivia] {
        self.trivia.as_ref().map_or(&[], |around| &around.trailing)
    }

    /// the trivia written before, taken out
    pub fn take_leading(&mut self) -> Vec<Trivia> {
        let trailing = self.take_trailing();
        let leading = self.trivia.take().map(|around| around.leading);
        self.trivia = Around::of(Vec::new(), trailing);
        leading.unwrap_or_default()
    }

    /// the comments written after it, taken out
    pub fn take_trailing(&mut self) -> Vec<Trivia> {
        let around = self.trivia.take().map(|around| *around).unwrap_or_default();
        self.trivia = Around::of(around.leading, Vec::new());
        around.trailing
    }

    /// set the trivia written before
    pub fn set_leading(&mut self, leading: Vec<Trivia>) {
        let trailing = self.take_trailing();
        self.trivia = Around::of(leading, trailing);
    }

    /// set the comments written after it
    pub fn set_trailing(&mut self, trailing: Vec<Trivia>) {
        let leading = self.take_leading();
        self.trivia = Around::of(leading, trailing);
    }

    /// each trivia, before and after, changed by `f`
    pub fn map_trivia(mut self, mut f: impl FnMut(Trivia) -> Trivia) -> Self {
        let leading = self.take_leading().into_iter().map(&mut f).collect();
        let trailing = self.take_trailing().into_iter().map(&mut f).collect();
        self.trivia = Around::of(leading, trailing);
        self
    }

    /// the same place and comments, with another value
    pub fn with_value<U>(&self, value: U) -> Token<U> {
        Token {
            value,
            span: self.span,
            trivia: self.trivia.clone(),
        }
    }

    /// change the value, keep the place and comments
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Token<U> {
        Token {
            value: f(self.value),
            span: self.span,
            trivia: self.trivia,
        }
    }

    /// a comment is written before
    pub fn has_comment(&self) -> bool {
        self.leading()
            .iter()
            .any(|item| !matches!(item, Trivia::BlankLines(_)))
    }
}

// ============================================================================
// Builder
// ============================================================================

/// a `Token` being built: its trivia is added in order
#[derive(Debug)]
pub struct TokenBuilder<T> {
    leading: Vec<Trivia>,
    value: T,
    span: Span,
    trailing: Vec<Trivia>,
}

impl<T> TokenBuilder<T> {
    /// add an item written before, as written
    pub fn item(mut self, item: Trivia) -> Self {
        self.leading.push(item);
        self
    }

    /// add the items written before, in order
    pub fn items(self, items: impl IntoIterator<Item = Trivia>) -> Self {
        items.into_iter().fold(self, Self::item)
    }

    /// the comments written after it on its line
    pub fn trailing(mut self, trailing: Vec<Trivia>) -> Self {
        self.trailing = trailing;
        self
    }

    pub fn build(self) -> Token<T> {
        Token {
            value: self.value,
            span: self.span,
            trivia: Around::of(self.leading, self.trailing),
        }
    }
}

/// used by the parser errors to print the expected tokens
impl<T> std::fmt::Display for Token<T>
where
    T: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl<T> Spanned for Token<T> {
    fn span(&self) -> Span {
        self.span
    }
}

/// the tokens of a source, in order
pub struct TokenStream {
    /// the source they were lexed from
    source: SourceId,
    /// the kind of the source
    kind: FileKind,
    tokens: Vec<Token<TokenKind>>,
}

impl TokenStream {
    /// the `tokens` of `source`, of `kind`, in order
    pub fn new(source: SourceId, kind: FileKind, tokens: Vec<Token<TokenKind>>) -> Self {
        Self {
            source,
            kind,
            tokens,
        }
    }

    /// the source they were lexed from
    pub fn source(&self) -> &SourceId {
        &self.source
    }

    /// the kind of the source
    pub fn kind(&self) -> FileKind {
        self.kind
    }

    /// span of the last token, empty at 0 if there is none
    pub fn last_span(&self) -> Span {
        self.tokens.last().map_or_else(Span::default, Spanned::span)
    }

    /// the tokens, in order
    pub fn iter(&self) -> std::slice::Iter<'_, Token<TokenKind>> {
        self.tokens.iter()
    }

    /// end of the last token
    pub fn last_offset(&self) -> u32 {
        self.last_span().end()
    }
}

impl IntoIterator for TokenStream {
    type Item = Token<TokenKind>;
    type IntoIter = std::vec::IntoIter<Token<TokenKind>>;

    fn into_iter(self) -> Self::IntoIter {
        self.tokens.into_iter()
    }
}

/// span from the first to the last token, empty at 0 if there is none
impl Spanned for TokenStream {
    fn span(&self) -> Span {
        match (self.tokens.first(), self.tokens.last()) {
            (Some(first), Some(last)) => first.span() + last.span(),
            _ => Span::default(),
        }
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<T> Token<T> {
    /// the comments and blank lines before it, and the break that ends them
    pub fn pretty_leading<Builder>(&self, b: &Builder) -> RcDoc<'_, Builder::Annot>
    where
        Builder: DocBuilder,
        for<'x> RcDoc<'x, Builder::Annot>:
            AnnotateComment<'x, Builder::Annot> + AnnotateDocumentation<'x, Builder::Annot>,
    {
        let mut last_is_comment = false;
        let mut doc = Builder::nil();
        for item in self.leading() {
            if last_is_comment {
                doc = doc.append(Builder::hardline());
            }
            match item {
                Trivia::BlankLines(count) => {
                    last_is_comment = false;
                    doc = (0..*count).fold(doc, |doc, _| doc.append(Builder::hardline()));
                }
                comment @ (Trivia::Comment(_) | Trivia::DocComment(_)) => {
                    last_is_comment = true;
                    doc = doc.append(comment.pretty(b));
                }
            };
        }
        doc.append(match self.leading().last() {
            Some(Trivia::DocComment(_)) => Builder::hardline(),
            Some(Trivia::Comment(_)) => Builder::line(),
            _ => Builder::nil(),
        })
    }

    /// the comments after it, each after a space
    pub fn pretty_trailing<Builder>(&self, b: &Builder) -> RcDoc<'_, Builder::Annot>
    where
        Builder: DocBuilder,
        for<'x> RcDoc<'x, Builder::Annot>:
            AnnotateComment<'x, Builder::Annot> + AnnotateDocumentation<'x, Builder::Annot>,
    {
        self.trailing().iter().fold(Builder::nil(), |doc, item| {
            doc.append(Builder::space()).append(item.pretty(b))
        })
    }
}

/// the comments and blank lines before, the value, the comments after
impl<T, Builder> Pretty<Builder> for Token<T>
where
    T: Pretty<Builder>,
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>:
        AnnotateComment<'x, Builder::Annot> + AnnotateDocumentation<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        self.pretty_leading(b)
            .append(self.value.pretty(b))
            .append(self.pretty_trailing(b))
    }
}

/// one token per line
impl<Builder> Pretty<Builder> for TokenStream
where
    Builder: DocBuilder,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateKind<'x, Builder::Annot>
        + AnnotateIdentifier<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateKeyword<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        RcDoc::intersperse(
            self.iter().map(|token| token.pretty(b)),
            Builder::hardline(),
        )
        .group()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trivia_allocated_only_when_some() {
        let mut token = Token::builder((), Span::new(0, 1)).build();
        assert!(token.trivia.is_none());
        token.set_trailing(vec![Comment::from(" c ").into()]);
        token.set_leading(vec![Trivia::BlankLines(1)]);
        assert!(token.trivia.is_some());
        token.take_leading();
        assert!(token.trivia.is_some());
        token.take_trailing();
        // all taken: nothing allocated
        assert!(token.trivia.is_none());
    }
}
