//! `Message`: the text of an error, made of normal and important parts, items and lines.

use std::fmt::Display;

// ============================================================================
// Message Kind
// ============================================================================

#[derive(Debug, Clone)]
pub(crate) enum MessageKind {
    Normal(String),
    Important(String),
    /// an entry of a list, on a line of its own after a bullet: its text,
    /// and the items nested under it
    Item {
        text: Message,
        nested: Message,
    },
    NewLine,
}

// ============================================================================
// Message
// ============================================================================

/// a message of an error: its text, its items and its lines, each part normal or important
#[derive(Debug, Clone)]
pub struct Message(pub(crate) Vec<MessageKind>);
impl Message {
    /// empty message
    pub fn nil() -> Self {
        Self(Vec::new())
    }

    /// add a part, merged with the last one if they have the same kind
    fn add_kind(&mut self, kind: MessageKind) {
        match (kind, self.0.last_mut()) {
            (MessageKind::Normal(text), Some(MessageKind::Normal(last)))
            | (MessageKind::Important(text), Some(MessageKind::Important(last))) => {
                last.push_str(&text);
            }
            (kind, _) => self.0.push(kind),
        }
    }

    /// append doc
    pub fn append(mut self, doc: Self) -> Self {
        for kind in doc.0 {
            self.add_kind(kind);
        }
        self
    }

    /// append doc if condition is true
    pub fn append_if<F>(self, cond: bool, f_doc: F) -> Self
    where
        F: FnOnce() -> Self,
    {
        if cond { self.append(f_doc()) } else { self }
    }

    /// append optional document
    pub fn append_opt(self, doc: Option<Self>) -> Self {
        match doc {
            Some(doc) => self.append(doc),
            None => self,
        }
    }

    /// intersperse document
    pub fn intersperse<I>(docs: I, sep: Self) -> Self
    where
        I: IntoIterator<Item = Self>,
    {
        let mut add_sep = false;
        let mut doc = Self::nil();
        for cur_doc in docs {
            if add_sep {
                doc = doc.append(sep.clone());
            } else {
                add_sep = true;
            }
            doc = doc.append(cur_doc);
        }
        doc
    }

    /// one item: an element named by the grammar or the code (`"*)"`,
    /// `[0..1]`, `IDENTIFIER "x"`), its text as written, quotes included
    /// for a literal
    pub fn item(text: impl Display) -> Self {
        Self(vec![MessageKind::Item {
            text: Self::text(text).important(),
            nested: Self::nil(),
        }])
    }

    /// one item for each of `texts`, in order; a list of one is no list:
    /// its text alone, important
    pub fn items<I>(texts: I) -> Self
    where
        I: IntoIterator,
        I::Item: Display,
    {
        let mut texts: Vec<_> = texts.into_iter().collect();
        match texts.len() {
            1 => Self::text(texts.remove(0)).important(),
            _ => Self(
                texts
                    .into_iter()
                    .flat_map(|text| Self::item(text).0)
                    .collect(),
            ),
        }
    }

    /// `items` nested under the last item of the message
    pub fn with_nested(mut self, items: Self) -> Self {
        match self.0.last_mut() {
            Some(MessageKind::Item { nested, .. }) => nested.0.extend(items.0),
            _ => self.0.extend(items.0),
        }
        self
    }

    /// text message by default is normal
    pub fn text(text: impl Display) -> Self {
        Self(vec![MessageKind::Normal(text.to_string())])
    }

    /// with text message
    pub fn with_text(mut self, text: impl Display) -> Self {
        self.add_kind(MessageKind::Normal(text.to_string()));
        self
    }

    /// make text quoted
    pub fn quoted(text: impl Display) -> Self {
        Self::text(format!("\"{text}\""))
    }

    /// with quoted text message
    pub fn with_quoted(self, text: impl Display) -> Self {
        self.append(Self::quoted(text))
    }

    /// add new line in message
    pub fn line() -> Self {
        Self(vec![MessageKind::NewLine])
    }

    /// with line in message
    pub fn with_line(self) -> Self {
        self.append(Self::line())
    }

    /// make every part normal
    pub fn normal(self) -> Self {
        Self(
            self.0
                .into_iter()
                .map(|kind| match kind {
                    MessageKind::Normal(text) | MessageKind::Important(text) => {
                        MessageKind::Normal(text)
                    }
                    kind @ (MessageKind::Item { .. } | MessageKind::NewLine) => kind,
                })
                .collect(),
        )
    }

    /// make every part important
    pub fn important(self) -> Self {
        Self(
            self.0
                .into_iter()
                .map(|kind| match kind {
                    MessageKind::Normal(text) | MessageKind::Important(text) => {
                        MessageKind::Important(text)
                    }
                    kind @ (MessageKind::Item { .. } | MessageKind::NewLine) => kind,
                })
                .collect(),
        )
    }

    /// a list right from its start: its first part an item
    pub(crate) fn starts_with_item(&self) -> bool {
        matches!(self.0.first(), Some(MessageKind::Item { .. }))
    }

    pub fn is_nil(&self) -> bool {
        self.0.is_empty()
    }
}

// ============================================================================
// Conversions
// ============================================================================

impl Default for Message {
    fn default() -> Self {
        Self::nil()
    }
}

impl From<Option<Message>> for Message {
    fn from(opt: Option<Message>) -> Self {
        opt.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the kind of each part, its text for a text
    fn kinds(m: &Message) -> Vec<String> {
        m.0.iter()
            .map(|kind| match kind {
                MessageKind::Normal(text) => format!("n:{text}"),
                MessageKind::Important(text) => format!("i:{text}"),
                MessageKind::Item { .. } => "item".to_string(),
                MessageKind::NewLine => "line".to_string(),
            })
            .collect()
    }

    #[test]
    fn add_kind_merges_with_the_last_of_the_same_kind() {
        let mut m = Message::text("a");
        m.add_kind(MessageKind::Normal("b".to_string()));
        m.add_kind(MessageKind::Important("c".to_string()));
        m.add_kind(MessageKind::Important("d".to_string()));
        assert_eq!(kinds(&m), ["n:ab", "i:cd"]);
    }

    #[test]
    fn add_kind_never_merges_lines_and_items() {
        let mut m = Message::nil();
        m.add_kind(MessageKind::NewLine);
        m.add_kind(MessageKind::NewLine);
        m.add_kind(MessageKind::Normal("a".to_string()));
        let m = m.append(Message::item("x")).append(Message::item("y"));
        assert_eq!(kinds(&m), ["line", "line", "n:a", "item", "item"]);
    }

    #[test]
    fn starts_with_item_only_a_list_from_its_start() {
        assert!(Message::items(["a", "b"]).starts_with_item());
        assert!(!Message::items(["a"]).starts_with_item());
        assert!(
            !Message::text("a")
                .append(Message::item("b"))
                .starts_with_item()
        );
        assert!(!Message::nil().starts_with_item());
    }
}
