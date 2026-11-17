//! Tokens: a value of the source, its span and the trivia written before it
//! (comments, blank lines); a `.` also keeps the comments written after it on
//! its line. The lexer makes `Token<TokenKind>`s, pir keeps a
//! `Token<…>` for every part of the source (keywords, operators, names).

use crate::location::{FileKind, SourceId, Span, Spanned};
use num_bigint::BigUint;

pub mod printer;
mod trivia;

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

/// the trivia around a token
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Around {
    /// trivia written before, in order
    leading: Vec<Trivia>,
    /// comments written after it on its line, in order: only after the `.`
    /// of a command, so that they document nothing after it
    trailing: Vec<Trivia>,
}

impl Around {
    /// `leading` and `trailing`, none if both are empty
    fn of(leading: Vec<Trivia>, trailing: Vec<Trivia>) -> Option<Box<Around>> {
        (!leading.is_empty() || !trailing.is_empty())
            .then(|| Box::new(Around { leading, trailing }))
    }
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
            .any(|item| !matches!(item, Trivia::BlankLines))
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
    /// add an item written before: blank lines once in a row, and a comment
    /// drops the blank lines alone before it
    pub fn item(mut self, item: Trivia) -> Self {
        match item {
            Trivia::BlankLines => {
                if !matches!(self.leading.last(), Some(Trivia::BlankLines)) {
                    self.leading.push(Trivia::BlankLines);
                }
            }
            comment => {
                if matches!(self.leading.as_slice(), [Trivia::BlankLines]) {
                    self.leading.pop();
                }
                self.leading.push(comment);
            }
        }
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

// ============================================================================
// Token kind
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operator {
    Colon,
    EqDef,
    LParen,
    RParen,
    Dot,
}

impl std::fmt::Display for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operator::Colon => write!(f, ":"),
            Operator::EqDef => write!(f, ":="),
            Operator::LParen => write!(f, "("),
            Operator::RParen => write!(f, ")"),
            Operator::Dot => write!(f, "."),
        }
    }
}

/// a number as written: its value, and its text
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Number {
    pub value: BigUint,
    /// as written, base prefix and `_` kept: `1_000`, `0x2A`
    pub text: String,
}

/// a command of a sandbox: `#` then its name, one token
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Eval,
    Check,
    Help,
}

impl Command {
    pub const ALL: [Command; 3] = [Command::Eval, Command::Check, Command::Help];

    /// its name, without the `#`
    pub fn name(self) -> &'static str {
        match self {
            Command::Eval => "eval",
            Command::Check => "check",
            Command::Help => "help",
        }
    }

    /// the command named `name`, without the `#`
    pub fn of(name: &str) -> Option<Self> {
        match name {
            "eval" => Some(Command::Eval),
            "check" => Some(Command::Check),
            "help" => Some(Command::Help),
            _ => None,
        }
    }
}

impl std::fmt::Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    Command(Command),
    Number(Number),
    Character(char),
    Operator(Operator),
    EndOfInput,
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::Identifier(s) => write!(f, "{s}"),
            TokenKind::Command(command) => write!(f, "{command}"),
            TokenKind::Number(n) => write!(f, "{}", n.text),
            TokenKind::Character(c) => write!(f, "'{c}'"),
            TokenKind::Operator(op) => write!(f, "{op}"),
            TokenKind::EndOfInput => write!(f, "end of input"),
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trivia_allocated_only_when_some() {
        let mut token = Token::builder((), Span::new(0, 1)).build();
        assert!(token.trivia.is_none());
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
        // all taken: nothing allocated
        assert!(token.trivia.is_none());
    }
}
