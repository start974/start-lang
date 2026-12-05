//! The history of the inputs of `startlang tui`: recalled with the arrows, kept in
//! a file between two sessions.

use std::io;
use std::path::Path;

// ============================================================================
// History
// ============================================================================

/// the inputs run so far, oldest first, and where the user is in them; a
/// recalled input is a copy: editing it does not change the history
#[derive(Debug, Default, PartialEq, Eq)]
pub struct History {
    inputs: Vec<String>,
    /// the input recalled, `None` while typing a new one
    position: Option<usize>,
    /// the input being typed when the history was entered, back after the
    /// newest input
    draft: String,
}

/// the inputs, oldest first
impl From<Vec<String>> for History {
    fn from(inputs: Vec<String>) -> Self {
        Self {
            inputs,
            ..Self::default()
        }
    }
}

impl History {
    /// an input just run; the same one twice in a row is kept once
    pub fn push(&mut self, input: String) {
        if self.inputs.last() != Some(&input) {
            self.inputs.push(input);
        }
        self.reset();
    }

    /// back to typing a new input
    pub fn reset(&mut self) {
        self.position = None;
    }

    /// the input before the one recalled; `current` is kept as the draft
    /// when the history is entered; `None` at the oldest one
    pub fn previous(&mut self, current: &str) -> Option<&str> {
        let position = match self.position {
            None if self.inputs.is_empty() => return None,
            None => {
                self.draft = current.to_string();
                self.inputs.len() - 1
            }
            Some(0) => return None,
            Some(position) => position - 1,
        };
        self.position = Some(position);
        Some(&self.inputs[position])
    }

    /// the input after the one recalled, or the draft after the newest one;
    /// `None` while typing a new input
    pub fn following(&mut self) -> Option<&str> {
        let position = self.position?;
        if position + 1 < self.inputs.len() {
            self.position = Some(position + 1);
            Some(&self.inputs[position + 1])
        } else {
            self.position = None;
            Some(&self.draft)
        }
    }

    /// the history saved in `path`; empty if there is none
    pub fn load(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        Self::from(text.lines().map(decode).collect::<Vec<_>>())
    }

    /// save the history in `path`, one input per line
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let lines: Vec<_> = self.inputs.iter().map(|input| encode(input)).collect();
        std::fs::write(path, lines.join("\n") + "\n")
    }
}

/// an input on one line: `\` and line breaks escaped
pub fn encode(input: &str) -> String {
    input.replace('\\', "\\\\").replace('\n', "\\n")
}

/// the input of a line written by `encode`
pub fn decode(line: &str) -> String {
    let mut input = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('n') => input.push('\n'),
                Some(other) => input.push(other),
                None => input.push('\\'),
            },
            (c, false) => input.push(c),
        }
    }
    input
}
