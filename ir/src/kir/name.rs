//! The name of a definition: written in the source, or fresh.

use crate::kir::Node;
use crate::location::{Span, Spanned, SpannedSet};

// ============================================================================
// Name
// ============================================================================

/// kind of a name: written in the source, or fresh, made by the resolution
/// for an expression without name (the one of an `Eval`, a `TypeOf`; never
/// a type); a fresh name is never in scope
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameKind {
    Source(String),
    /// shown `_`
    Fresh,
}

/// name of a definition, its span the one of the definition:
/// the written name, or the expression a fresh name names
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    kind: NameKind,
    span: Span,
}

impl Name {
    /// a fresh name, of the default span: set it with `SpannedSet`
    pub fn fresh() -> Self {
        Name {
            kind: NameKind::Fresh,
            span: Span::default(),
        }
    }

    /// its kind
    pub fn kind(&self) -> &NameKind {
        &self.kind
    }

    /// the name written in the source, none when fresh
    pub fn source(&self) -> Option<&str> {
        match &self.kind {
            NameKind::Source(name) => Some(name),
            NameKind::Fresh => None,
        }
    }

    /// the name, `_` when fresh
    pub fn value(&self) -> &str {
        match &self.kind {
            NameKind::Source(name) => name,
            NameKind::Fresh => "_",
        }
    }
}

impl Spanned for Name {
    fn span(&self) -> Span {
        self.span
    }
}

impl SpannedSet for Name {
    fn set_span(&mut self, span: Span) {
        self.span = span;
    }
}

/// a name written in the source, of the default span: set it with
/// `SpannedSet`
impl From<String> for Name {
    fn from(name: String) -> Self {
        Name {
            kind: NameKind::Source(name),
            span: Span::default(),
        }
    }
}

/// a name written in the source
impl From<Node<String>> for Name {
    fn from(name: Node<String>) -> Self {
        Name {
            kind: NameKind::Source(name.value),
            span: name.span,
        }
    }
}
