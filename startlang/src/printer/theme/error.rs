//! The look of the errors: each part (header, text, note), normal or
//! important, and the label under the code.

use super::Style;
use colored::Color;
use diagnostic::printer::{Ann, Part};
use std::fmt;

// ============================================================================
// Theme
// ============================================================================

/// the look of each piece of an error, and of its label;
/// `Theme::default()` has no color, neither has its frame
#[derive(Debug, Clone, Default)]
pub struct Theme {
    head: Style,
    head_important: Style,
    text: Style,
    text_important: Style,
    note: Style,
    note_important: Style,
    label: ariadne::Color,
    /// whether the report is colored: its frame, `Note:`, its label
    colored: bool,
    bullets: Vec<char>,
}

impl Theme {
    /// with colors, for a terminal: red, the notes in yellow
    pub fn colored() -> Self {
        Self {
            head: Style::color(Color::Red),
            head_important: Style::color(Color::Red).bold(),
            text: Style::default(),
            text_important: Style::color(Color::Red).bold(),
            note: Style::color(Color::Yellow),
            note_important: Style::color(Color::Yellow).bold(),
            label: ariadne::Color::Red,
            colored: true,
            bullets: vec!['-', '*', '+'],
        }
    }

    /// write `text` with the look of `ann`
    pub fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let style = match (ann.part, ann.important) {
            (Part::Head, false) => self.head,
            (Part::Head, true) => self.head_important,
            (Part::Text, false) => self.text,
            (Part::Text, true) => self.text_important,
            (Part::Note, false) => self.note,
            (Part::Note, true) => self.note_important,
        };
        write!(out, "{}", style.paint(text))
    }

    /// the color of the label under the code
    pub fn label(&self) -> ariadne::Color {
        self.label
    }

    /// whether the report is colored: its frame, `Note:`, its label
    pub fn is_colored(&self) -> bool {
        self.colored
    }

    pub fn bullets(&self) -> &[char] {
        &self.bullets
    }
}
