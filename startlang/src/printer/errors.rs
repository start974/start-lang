//! The errors: printed on stderr with their place in the source, and the exit
//! code they give.

use super::Printer;
use ariadne::Cache;
use diagnostic::Diagnostic;
use diagnostic::printer::ErrorPrinter;
use ir::location::SourceId;
use std::fmt;

// ============================================================================
// Printing
// ============================================================================

impl Printer {
    /// text of an error, with its place in the source, read in the cache
    pub fn render_error<D>(&self, err: &D, source: &SourceId) -> String
    where
        D: Diagnostic + ?Sized,
    {
        ErrorPrinter::render(self, err, source)
    }

    /// print every error of `source`, read in the cache
    pub fn errors<D>(&mut self, mut errs: Vec<D>, source: &SourceId)
    where
        D: Diagnostic,
    {
        // in source order (stable: same place keeps the pass order)
        errs.sort_by_key(|err| err.span());
        for err in &errs {
            self.fail(err, source);
        }
    }

    /// print the error of `source`, read in the cache, and update the exit
    /// code
    pub fn fail<D>(&mut self, err: &D, source: &SourceId)
    where
        D: Diagnostic + ?Sized,
    {
        self.eprint(err, source);
        self.code = if self.code == 0 { err.code().into() } else { 1 };
    }
}

// ============================================================================
// Look of the errors
// ============================================================================

/// the errors in the look of their theme
impl ErrorPrinter for Printer {
    fn write(
        &self,
        ann: &diagnostic::printer::Ann,
        text: &str,
        out: &mut impl fmt::Write,
    ) -> fmt::Result {
        self.error_theme.write(ann, text, out)
    }

    fn label(&self) -> ariadne::Color {
        self.error_theme.label()
    }

    fn colored(&self) -> bool {
        self.error_theme.is_colored()
    }

    fn bullets(&self) -> &[char] {
        self.error_theme.bullets()
    }

    fn cache(&self) -> impl Cache<SourceId> + '_ {
        &self.sources
    }

    fn add_source(&mut self, id: SourceId, content: &str) {
        self.sources.add(id, content);
    }
}
