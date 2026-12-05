//! Tokens → `pir::File`: the whole token stream at once.

mod error;
mod parser;

pub use error::Error;

use diagnostic::Partial;
use ir::location::{FileKind, Spanned};
use ir::pir;
use ir::token::{Token, TokenKind, TokenStream};

use parser::{file_code, file_sandbox};

type ErrorChumsky<'tokens> = chumsky::error::Rich<'tokens, &'tokens Token<TokenKind>>;

// ============================================================================
// Parsing
// ============================================================================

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
        let eoi = crate::common::chumsky_span::simple(last);
        let tokens = self
            .iter()
            .map(|token| {
                let span = token.span();
                (token, crate::common::chumsky_span::simple(span))
            })
            .collect::<Vec<_>>();
        let input = tokens.map(eoi, |(token, span)| (token, span));

        // each kind of file has its own grammar
        let source = self.source().clone();
        let (file, errs) = match self.kind() {
            FileKind::Code => file_code(source).parse(input),
            FileKind::Sandbox => file_sandbox(source).parse(input),
        }
        .into_output_errors();
        // chumsky gives no file only with an error
        let file = file.unwrap_or_else(|| match self.kind() {
            FileKind::Code => pir::FileCode {
                source: self.source().clone(),
                commands: Vec::new(),
                end: None,
            }
            .into(),
            FileKind::Sandbox => pir::FileSandbox {
                source: self.source().clone(),
                commands: Vec::new(),
                end: None,
            }
            .into(),
        });
        Partial::ok(file).with_errors(errs.iter().map(Error::of))
    }
}
