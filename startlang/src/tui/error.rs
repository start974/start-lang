//! The errors of `startlang tui`: no terminal (TUI-002), then every pass on an
//! input.

use diagnostic::{Diagnostic, Message};
use location::{Span, Spanned};
use pass::{inference, lexing, lowering, parsing, resolution, type_checking};

// ============================================================================
// No terminal
// ============================================================================

/// `startlang tui` started without a terminal (stdin or stdout redirected)
/// (TUI-002): at no place of a source, its header and its help only
#[derive(Debug, Clone)]
pub struct NoTerminal;

impl Spanned for NoTerminal {
    fn span(&self) -> Span {
        Span::default()
    }
}

// ============================================================================
// Diagnostic
// ============================================================================

/// the tag of the errors of this pass
const TAG: &str = "TUI";

impl Diagnostic for NoTerminal {
    fn tag(&self) -> &'static str {
        TAG
    }

    fn code(&self) -> u8 {
        2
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

// ============================================================================
// Error
// ============================================================================

/// an error of the tool: each kind a `Diagnostic` of its own, the variant
/// at hand giving each part
#[derive(Debug, Clone, Spanned, Diagnostic)]
pub enum Error {
    /// started without a terminal (TUI-002)
    NoTerminal(NoTerminal),
    Lexing(lexing::Error),
    Parsing(parsing::Error),
    Lowering(lowering::Error),
    Resolution(resolution::Error),
    Inference(inference::Error),
    TypeChecking(type_checking::Error),
}

// ============================================================================
// Conversions
// ============================================================================

impl From<NoTerminal> for Error {
    fn from(err: NoTerminal) -> Self {
        Error::NoTerminal(err)
    }
}

impl From<lexing::Error> for Error {
    fn from(err: lexing::Error) -> Self {
        Error::Lexing(err)
    }
}

impl From<parsing::Error> for Error {
    fn from(err: parsing::Error) -> Self {
        Error::Parsing(err)
    }
}

impl From<lowering::Error> for Error {
    fn from(err: lowering::Error) -> Self {
        Error::Lowering(err)
    }
}

impl From<resolution::Error> for Error {
    fn from(err: resolution::Error) -> Self {
        Error::Resolution(err)
    }
}

impl From<inference::Error> for Error {
    fn from(err: inference::Error) -> Self {
        Error::Inference(err)
    }
}

impl From<type_checking::Error> for Error {
    fn from(err: type_checking::Error) -> Self {
        Error::TypeChecking(err)
    }
}
