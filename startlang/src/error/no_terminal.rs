//! `startlang tui` started without a terminal (stdin or stdout redirected) (131).

use diagnostic::{Diagnostic, Message};
use ir::location::{Span, Spanned};

/// `startlang tui` started without a terminal (stdin or stdout redirected)
/// (131): at no place of a source, its header and its help only
#[derive(Debug, Clone)]
pub struct NoTerminal;

impl Spanned for NoTerminal {
    fn span(&self) -> Span {
        Span::default()
    }
}

impl Diagnostic for NoTerminal {
    fn code(&self) -> i32 {
        131
    }

    fn title(&self) -> Message {
        Message::text("The TUI needs a terminal.")
    }

    /// no place in a source: no text under it
    fn text(&self) -> Message {
        Message::nil()
    }

    fn help(&self) -> Message {
        Message::text("run `startlang tui` in a terminal, without redirecting its input or output")
    }
}
