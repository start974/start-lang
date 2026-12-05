//! Definitions that use each other (505).

use super::TAG;
use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};
use ir::sir;

// ============================================================================
// Cycle
// ============================================================================

/// the definitions named `names` use each other, each one the next, the
/// last one the first: reported on the first name (505)
#[derive(Debug, Clone)]
pub struct Cycle {
    names: Vec<sir::Node<String>>,
}

impl Cycle {
    /// `names`, at least one
    pub(in crate::resolution) fn new(names: Vec<&sir::Node<String>>) -> Self {
        Cycle {
            names: names.into_iter().cloned().collect(),
        }
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

impl Spanned for Cycle {
    fn span(&self) -> Span {
        self.names[0].span
    }
}

impl Diagnostic for Cycle {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        5
    }

    fn title(&self) -> Message {
        Message::text("Cycle of definitions.")
    }

    fn text(&self) -> Message {
        // `a → b → a`
        let names = &self.names;
        let shown =
            (names.iter().chain(&names[..1])).map(|name| Message::text(&name.value).important());
        Message::intersperse(shown, Message::text(" → ")).with_text(": each one uses the next.")
    }

    fn help(&self) -> Message {
        Message::text("a definition cannot use itself, even through others")
    }
}
