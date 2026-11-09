use crate::message::Message;
use ariadne::{Cache, Config, IndexType, Label, ReportKind};
use ir::location::{Location, Report, SourceId, Span, Spanned, SpannedSet};
use pp::theme::Theme;

#[derive(Debug)]
pub struct Error {
    code: i32,
    header: Message,
    span: Span,
    text: Option<Message>,
    /// what the pass expected here, and what it found instead
    expected_found: Option<(Message, Message)>,
    /// how the pass corrected the error to go on
    recovery: Option<Message>,
    /// how the user can fix the error
    help: Option<Message>,
}

impl Error {
    /// create new error
    pub fn new(code: i32, header: Message) -> Self {
        Self {
            code,
            header,
            span: Span::default(),
            text: None,
            expected_found: None,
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
        self.expected_found.as_ref().map(|(expected, _)| expected)
    }

    pub fn found(&self) -> Option<&Message> {
        self.expected_found.as_ref().map(|(_, found)| found)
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
        .filter(|(_, message)| !message.is_nil())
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

    /// what the pass expected here, and what it found instead
    pub fn with_expected_found(mut self, expected: Message, found: Message) -> Self {
        self.expected_found = Some((expected, found));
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

    /// report of error; ariadne only names `Note` and `Help`: the expected,
    /// found and recovery are in its note
    fn report<'a, 'id>(&self, id_source: &'a SourceId, theme: &Theme) -> Report<'a, 'id> {
        let config = Config::default().with_index_type(IndexType::Byte);
        let loc = Location::new(id_source, self.span);
        let mut report_builder = Report::build(ReportKind::Error, loc)
            .with_config(config)
            .with_code(self.code)
            .with_message(self.header.make_string(&theme.error.head));
        if let Some(text) = &self.text {
            let mut label = Label::new(loc).with_message(text.make_string(&theme.error.text));
            if let Some(color) = theme.error.label_color() {
                label = label.with_color(*color);
            }
            report_builder.add_label(label)
        }
        // one note, so that ariadne does not number it
        if let Some(note) = self.note(theme) {
            report_builder.add_note(note);
        }
        if let Some(help) = &self.help {
            report_builder.add_help(help.make_string(&theme.error.note));
        }
        report_builder.finish()
    }

    /// the expected, found and recovery, one per line, their names aligned
    fn note(&self, theme: &Theme) -> Option<String> {
        let named = self.named();
        let width = named.iter().map(|(name, _)| name.len()).max()? + 2;
        let lines: Vec<String> = named
            .iter()
            .flat_map(|(name, message)| {
                let text = message.make_string(&theme.error.note);
                let name = format!("{name}:");
                text.lines()
                    .enumerate()
                    .map(|(i, line)| match i {
                        0 => format!("{name:<width$}{line}"),
                        _ => format!("{:width$}{line}", ""),
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        // `Note:` alone on its line, the named messages under it
        Some(format!("\n{}", lines.join("\n")))
    }

    /// text of the error, with its place in the source
    pub fn render(
        &self,
        id_source: &SourceId,
        theme: &Theme,
        cache: impl Cache<SourceId>,
    ) -> String {
        let mut text = Vec::new();
        self.report(id_source, theme)
            .write(cache, &mut text)
            .expect("writing to memory does not fail");
        String::from_utf8(text).expect("ariadne writes UTF-8")
    }

    /// print error on stderr
    pub fn eprint(&self, id_source: &SourceId, theme: &Theme, cache: &mut impl Cache<SourceId>) {
        eprint!("{}", self.render(id_source, theme, cache));
    }
}

impl Spanned for Error {
    fn span(&self) -> Span {
        self.span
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

#[derive(Debug)]
pub struct Errors {
    source_id: SourceId,
    errs: Vec<Error>,
}

impl Errors {
    pub fn with_source_id(mut self, source_id: SourceId) -> Self {
        self.source_id = source_id;
        self
    }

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

    /// print all errors on stderr
    pub fn eprint(&self, theme: &Theme, cache: &mut impl Cache<SourceId>) {
        for err in &self.errs {
            err.eprint(&self.source_id, theme, cache);
        }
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

/// no error
impl Default for Errors {
    fn default() -> Self {
        Self {
            source_id: SourceId::Unknown,
            errs: Vec::new(),
        }
    }
}

impl From<Error> for Errors {
    fn from(e: Error) -> Self {
        Self {
            source_id: SourceId::Unknown,
            errs: vec![e],
        }
    }
}

impl FromIterator<Error> for Errors {
    fn from_iter<T: IntoIterator<Item = Error>>(iter: T) -> Self {
        Self {
            source_id: SourceId::Unknown,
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
    use pp::MessageTheme;

    #[test]
    fn error_report() {
        let theme = MessageTheme::default();
        let error = Error::new(1001, Message::text("Test error"))
            .with_span(Span::new(0, 5))
            .with_text(Message::text("This is a test error message."))
            .with_expected_found(Message::text("This is a note."), Message::nil())
            .with_help(Message::text("This is a help."));
        assert_eq!(error.code(), 1001);
        assert_eq!(error.header().make_string(&theme), "Test error");
        assert_eq!(
            error.text().unwrap().make_string(&theme),
            "This is a test error message."
        );
        assert_eq!(
            error.expected().unwrap().make_string(&theme),
            "This is a note."
        );
        assert_eq!(error.help().unwrap().make_string(&theme), "This is a help.");
        assert_eq!(error.span(), Span::new(0, 5));
    }

    #[test]
    fn named_in_their_order_without_the_empty_ones() {
        let error = Error::new(1, Message::text("H"))
            .with_recovery(Message::text("skipped"))
            .with_expected_found(Message::nil(), Message::text("b"));
        let named: Vec<_> = error
            .named()
            .into_iter()
            .map(|(name, msg)| (name, msg.make_string(&MessageTheme::default())))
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
    fn rendered_expected_found_recovery_aligned_in_the_note() {
        let error = Error::new(202, Message::text("Parsing error"))
            .with_span(Span::new(5, 6))
            .with_text(Message::text("unexpected token."))
            .with_expected_found(Message::text("\":\", \".\""), Message::text("\"2\""))
            .with_recovery(Message::text("the command is skipped"))
            .with_help(Message::text("fix it"));
        let source = SourceId::Unknown;
        let cache = (source.clone(), ariadne::Source::from("Eval 2."));
        let rendered = error.render(&source, &Theme::default(), cache);
        let tail: Vec<_> = rendered.lines().rev().take(5).collect();
        assert_eq!(
            tail,
            [
                "───╯",
                "   │       Recovery: the command is skipped",
                "   │       Found:    \"2\"",
                "   │       Expected: \":\", \".\"",
                "   │ Note: ",
            ],
            "{rendered}"
        );
        assert!(rendered.contains("Help: fix it"), "{rendered}");
    }

    #[test]
    fn report_generation() {
        let theme = Theme::default();
        let error = Error::new(1002, Message::text("Another error"))
            .with_span(Span::new(10, 20))
            .with_text(Message::text("Detailed error description."));
        let report = error.report(&SourceId::Unknown, &theme);
        let dbg_str = format!("{report:?}");
        assert!(dbg_str.contains("Another error"));
        assert!(dbg_str.contains("1002"));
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
    fn source_id() {
        let err = Error::new(1001, Message::text("Header")).with_span(Span::new(0, 1));
        let errs = Errors::from(err);
        assert_eq!(errs.source_id, SourceId::Unknown);
        let errs = errs.with_source_id(SourceId::File("test.snbx".into()));
        assert_eq!(errs.source_id, SourceId::File("test.snbx".into()));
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
