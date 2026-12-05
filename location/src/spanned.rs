//! What has a span (`Spanned`), and what can be given one (`SpannedSet`).

use crate::Span;

// ============================================================================
// Spanned
// ============================================================================

/// a node that has a span
pub trait Spanned {
    /// get span
    fn span(&self) -> Span;
}

// ============================================================================
// Spanned set
// ============================================================================

/// a node whose span can be set
pub trait SpannedSet: Sized {
    /// set span
    fn set_span(&mut self, span: Span);

    /// with span
    fn with_span(mut self, span: Span) -> Self {
        self.set_span(span);
        self
    }
}
