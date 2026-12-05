//! Source → tokens: the whole source at once, up to `EndOfInput`.

mod base;
mod error;
mod lexer;

pub use error::{CustomError, Error, Unexpected};

use diagnostic::Partial;
use ir::location::{FileKind, SourceId};
use ir::token::TokenStream;

use lexer::lexer;

type ErrorChumsky<'src> = chumsky::error::Rich<'src, char>;

// ============================================================================
// Lexing
// ============================================================================

/// source → tokens: `text.lex(source, kind)`
pub trait Lexing {
    /// lex the whole text of `source`, of `kind`: the tokens it could read,
    /// the characters in error skipped, and every lexing error
    fn lex(&self, source: SourceId, kind: FileKind) -> Partial<TokenStream, Error>;
}

impl Lexing for str {
    fn lex(&self, source: SourceId, kind: FileKind) -> Partial<TokenStream, Error> {
        use chumsky::Parser as _;
        let (tokens, errs) = lexer().parse(self).into_output_errors();
        let errors = errs.iter().map(|err| Error::of(err, self));
        Partial::ok(TokenStream::new(source, kind, tokens.unwrap_or_default())).with_errors(errors)
    }
}
