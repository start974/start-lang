//! a diagnostic of the parts a test gives, nothing for the others; also the
//! one of the unit tests of `printer` (`#[path]`)

use diagnostic::{Diagnostic, Message};
use location::{Span, Spanned};

pub struct Parts {
    pub code: u8,
    pub title: Message,
    pub span: Span,
    pub text: Message,
    pub expected: Message,
    pub found: Message,
    pub recovery: Message,
    pub help: Message,
}

impl Parts {
    /// `code` and `title` only, at no place
    pub fn new(code: u8, title: &str) -> Self {
        Parts {
            code,
            title: Message::text(title),
            span: Span::default(),
            text: Message::nil(),
            expected: Message::nil(),
            found: Message::nil(),
            recovery: Message::nil(),
            help: Message::nil(),
        }
    }
}

impl Spanned for Parts {
    fn span(&self) -> Span {
        self.span
    }
}

impl Diagnostic for Parts {
    fn tag(&self) -> &'static str {
        "TST"
    }
    fn code(&self) -> u8 {
        self.code
    }
    fn title(&self) -> Message {
        self.title.clone()
    }
    fn text(&self) -> Message {
        self.text.clone()
    }
    fn expected(&self) -> Message {
        self.expected.clone()
    }
    fn found(&self) -> Message {
        self.found.clone()
    }
    fn recovery(&self) -> Message {
        self.recovery.clone()
    }
    fn help(&self) -> Message {
        self.help.clone()
    }
}
