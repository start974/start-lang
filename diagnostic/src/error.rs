#![allow(deprecated)] // the definitions themselves: only their uses warn

use crate::message::Message;
use location::{Span, Spanned, SpannedSet};

#[deprecated(note = "an error of a pass implements `Diagnostic`; the printer will print it")]
#[derive(Debug)]
pub struct Error {
    code: i32,
    header: Message,
    span: Span,
    text: Option<Message>,
    /// what the pass expected here
    expected: Option<Message>,
    /// what it found instead
    found: Option<Message>,
    /// how the pass corrected the error to go on
    recovery: Option<Message>,
    /// how the user can fix the error
    help: Option<Message>,
}

impl Error {
    /// the parts of `diagnostic` put together, until the errors of a source
    /// are `Diagnostic`s themselves
    pub fn of<D>(diagnostic: &D) -> Self
    where
        D: crate::Diagnostic + ?Sized,
    {
        Self::new(diagnostic.code(), diagnostic.title())
            .with_span(diagnostic.span())
            .with_text(diagnostic.text())
            .with_expected(diagnostic.expected())
            .with_found(diagnostic.found())
            .with_recovery(diagnostic.recovery())
            .with_help(diagnostic.help())
    }

    /// create new error
    pub fn new(code: i32, header: Message) -> Self {
        Self {
            code,
            header,
            span: Span::default(),
            text: None,
            expected: None,
            found: None,
            recovery: None,
            help: None,
        }
    }

    pub fn code(&self) -> i32 {
        self.code
    }

    pub fn header(&self) -> &Message {
        &self.header
    }

    pub fn text(&self) -> Option<&Message> {
        self.text.as_ref()
    }

    pub fn expected(&self) -> Option<&Message> {
        self.expected.as_ref()
    }

    pub fn found(&self) -> Option<&Message> {
        self.found.as_ref()
    }

    pub fn recovery(&self) -> Option<&Message> {
        self.recovery.as_ref()
    }

    /// the expected, found and recovery there are, with their name
    pub fn named(&self) -> Vec<(&'static str, &Message)> {
        [
            ("Expected", self.expected()),
            ("Found", self.found()),
            ("Recovery", self.recovery()),
        ]
        .into_iter()
        .filter_map(|(name, message)| Some((name, message?)))
        .collect()
    }

    pub fn help(&self) -> Option<&Message> {
        self.help.as_ref()
    }

    /// add text to error
    pub fn with_text(mut self, text: Message) -> Self {
        if !text.is_nil() {
            self.text = Some(text);
        }
        self
    }

    /// what the pass expected here; none if it is empty
    pub fn with_expected(mut self, expected: Message) -> Self {
        if !expected.is_nil() {
            self.expected = Some(expected);
        }
        self
    }

    /// what the pass found instead; none if it is empty
    pub fn with_found(mut self, found: Message) -> Self {
        if !found.is_nil() {
            self.found = Some(found);
        }
        self
    }

    /// say how the pass corrected the error to go on
    pub fn with_recovery(mut self, recovery: Message) -> Self {
        if !recovery.is_nil() {
            self.recovery = Some(recovery);
        }
        self
    }

    /// advise the user how to fix the error
    pub fn with_help(mut self, help: Message) -> Self {
        if !help.is_nil() {
            self.help = Some(help);
        }
        self
    }

    /// add span to error
    pub fn with_span(mut self, span: Span) -> Self {
        self.span = span;
        self
    }
}

impl Spanned for Error {
    fn span(&self) -> Span {
        self.span
    }
}

/// an `Error` is a diagnostic until each pass gives its own
impl crate::Diagnostic for Error {
    fn code(&self) -> i32 {
        self.code
    }

    fn title(&self) -> Message {
        self.header.clone()
    }

    fn text(&self) -> Message {
        self.text.clone().unwrap_or_else(Message::nil)
    }

    fn expected(&self) -> Message {
        self.expected.clone().unwrap_or_else(Message::nil)
    }

    fn found(&self) -> Message {
        self.found.clone().unwrap_or_else(Message::nil)
    }

    fn recovery(&self) -> Message {
        self.recovery.clone().unwrap_or_else(Message::nil)
    }

    fn help(&self) -> Message {
        self.help.clone().unwrap_or_else(Message::nil)
    }
}

impl SpannedSet for Error {
    fn set_span(&mut self, span: Span) {
        self.span = span;
    }
}

// ============================================================================
// Test
// ============================================================================
// ============================================================================
// Errors
// ============================================================================

/// the errors of a source, its source given when they are printed; none
/// by default
#[deprecated(note = "the errors of a source will be an iterator of `Diagnostic`")]
#[derive(Debug, Default)]
pub struct Errors {
    errs: Vec<Error>,
}

impl Errors {
    /// add error
    pub fn append(mut self, e: Error) -> Self {
        self.errs.push(e);
        self
    }

    /// combine two errors
    pub fn combine(mut self, mut other: Errors) -> Self {
        self.errs.append(&mut other.errs);
        self
    }

    /// errors in source order (stable: same place keeps the pass order)
    pub fn sorted(mut self) -> Self {
        self.errs
            .sort_by_key(|err| (err.span.start(), err.span.end()));
        self
    }

    /// number of errors
    pub fn len(&self) -> usize {
        self.errs.len()
    }

    /// no error
    pub fn is_empty(&self) -> bool {
        self.errs.is_empty()
    }

    /// exit code: the code of the only error, `1` for several, `0` for none
    pub fn code(&self) -> i32 {
        match self.errs.as_slice() {
            [] => 0,
            [err] => err.code(),
            _ => 1,
        }
    }
}

impl From<Error> for Errors {
    fn from(e: Error) -> Self {
        Self { errs: vec![e] }
    }
}

impl FromIterator<Error> for Errors {
    fn from_iter<T: IntoIterator<Item = Error>>(iter: T) -> Self {
        Self {
            errs: iter.into_iter().collect(),
        }
    }
}

impl IntoIterator for Errors {
    type Item = Error;
    type IntoIter = std::vec::IntoIter<Error>;

    fn into_iter(self) -> Self::IntoIter {
        self.errs.into_iter()
    }
}

impl Extend<Error> for Errors {
    fn extend<I: IntoIterator<Item = Error>>(&mut self, iter: I) {
        self.errs.extend(iter);
    }
}

impl<'a> IntoIterator for &'a Errors {
    type Item = &'a Error;
    type IntoIter = std::slice::Iter<'a, Error>;

    fn into_iter(self) -> Self::IntoIter {
        self.errs.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Message;
    use crate::printer::{ErrorPrinter as _, Part, Plain};

    #[test]
    fn error_report() {
        let printer = Plain;
        let error = Error::new(1001, Message::text("Test error"))
            .with_span(Span::new(0, 5))
            .with_text(Message::text("This is a test error message."))
            .with_expected(Message::text("This is a note."))
            .with_found(Message::nil())
            .with_help(Message::text("This is a help."));
        assert_eq!(error.code(), 1001);
        assert_eq!(printer.message(error.header(), Part::Text), "Test error");
        assert_eq!(
            printer.message(error.text().unwrap(), Part::Text),
            "This is a test error message."
        );
        assert_eq!(
            printer.message(error.expected().unwrap(), Part::Text),
            "This is a note."
        );
        assert_eq!(
            printer.message(error.help().unwrap(), Part::Text),
            "This is a help."
        );
        assert_eq!(error.span(), Span::new(0, 5));
        // nothing found: none
        assert!(error.found().is_none());
    }

    #[test]
    fn named_in_their_order_without_the_empty_ones() {
        let error = Error::new(1, Message::text("H"))
            .with_recovery(Message::text("skipped"))
            .with_expected(Message::nil())
            .with_found(Message::text("b"));
        let named: Vec<_> = error
            .named()
            .into_iter()
            .map(|(name, msg)| (name, Plain.message(msg, Part::Note)))
            .collect();
        assert_eq!(
            named,
            [
                ("Found", "b".to_string()),
                ("Recovery", "skipped".to_string())
            ]
        );
    }

    #[test]
    fn singleton() {
        let err = Error::new(1001, Message::text("Header")).with_span(Span::new(0, 1));
        let errs = Errors::from(err);

        assert_eq!(errs.code(), 1001);
        assert_eq!(errs.len(), 1);
    }

    #[test]
    fn append() {
        let err1 = Error::new(1001, Message::text("Header1")).with_span(Span::new(0, 1));
        let err2 = Error::new(1002, Message::text("Header2")).with_span(Span::new(2, 3));
        let errs = Errors::from(err1).append(err2);
        assert_eq!(errs.code(), 1);
        assert_eq!(errs.len(), 2);
    }

    #[test]
    fn combine() {
        let err1 = Error::new(1001, Message::text("Header1")).with_span(Span::new(0, 1));
        let err2 = Error::new(1002, Message::text("Header2")).with_span(Span::new(2, 3));
        let errs1 = Errors::from(err1);
        let errs2 = Errors::from(err2);
        let combined = errs1.combine(errs2);

        assert_eq!(combined.code(), 1);
        assert_eq!(combined.len(), 2);
    }

    #[test]
    fn sorted() {
        let at = |code, start| {
            Error::new(code, Message::text("H")).with_span(Span::new(start, start + 1))
        };
        let errs: Errors = vec![at(3, 8), at(1, 2), at(2, 8), at(0, 0)]
            .into_iter()
            .collect();
        let codes: Vec<i32> = errs.sorted().into_iter().map(|err| err.code()).collect();
        assert_eq!(codes, vec![0, 1, 3, 2]);
    }

    #[test]
    fn from_iter() {
        let err1 = Error::new(1001, Message::text("Header1")).with_span(Span::new(0, 1));
        let err2 = Error::new(1002, Message::text("Header2")).with_span(Span::new(2, 3));
        let errs: Errors = vec![err1, err2].into_iter().collect();

        assert_eq!(errs.code(), 1);
        assert_eq!(errs.len(), 2);

        let mut iter = errs.into_iter();
        assert_eq!(iter.next().unwrap().code(), 1001);
        assert_eq!(iter.next().unwrap().code(), 1002);
    }

    #[test]
    fn iterate_by_reference() {
        let errs: Errors = vec![
            Error::new(1001, Message::text("Header1")),
            Error::new(1002, Message::text("Header2")),
        ]
        .into_iter()
        .collect();
        let codes: Vec<_> = (&errs).into_iter().map(Error::code).collect();
        assert_eq!(codes, [1001, 1002]);
        assert_eq!(errs.len(), 2);
    }
}
