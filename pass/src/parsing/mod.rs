//! Tokens → `pir::File`: the whole token stream at once.

mod error;
mod parser;

pub use error::Error;

use diagnostic::Partial;
use ir::location::Spanned;
use ir::pir;
use ir::token::{Token, TokenKind, TokenStream};

use parser::file;

type ErrorChumsky<'tokens> = chumsky::error::Rich<'tokens, &'tokens Token<TokenKind>>;

/// tokens → `pir::File`: `tokens.parse()`
pub trait Parsing {
    /// parse the whole token stream: its commands, in a file of its source,
    /// the ones in error skipped (an empty file if nothing could be parsed),
    /// and every parsing error
    fn parse(&self) -> Partial<pir::File, Error>;
}

impl Parsing for TokenStream {
    fn parse(&self) -> Partial<pir::File, Error> {
        use chumsky::prelude::*;

        let last = self.last_span();
        let eoi = crate::utils::chumsky_span::simple(last);
        let tokens = self
            .iter()
            .map(|token| {
                let span = token.span();
                (token, crate::utils::chumsky_span::simple(span))
            })
            .collect::<Vec<_>>();
        let input = tokens.map(eoi, |(token, span)| (token, span));

        let (file, errs) = file(self.source().clone(), self.kind())
            .parse(input)
            .into_output_errors();
        // chumsky gives no file only with an error
        let file = file.unwrap_or_else(|| pir::File {
            source: self.source().clone(),
            kind: self.kind(),
            commands: Vec::new(),
            end: None,
        });
        Partial::ok(file).with_errors(errs.iter().map(Error::of))
    }
}
