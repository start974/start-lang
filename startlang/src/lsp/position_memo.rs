//! The positions of a text: a byte offset to a line and a column of the LSP.

use ir::location::Span;
use tower_lsp::lsp_types::{Position, Range};

// ============================================================================
// Position memo
// ============================================================================

/// the lines of a text, to turn a span into a range of the LSP
#[derive(Debug)]
pub struct PositionMemo {
    content: String,
    lines_offset: Vec<usize>,
}

impl PositionMemo {
    /// make a new position memo
    pub fn new(content: String) -> Self {
        Self {
            content,
            lines_offset: vec![0],
        }
    }

    /// get position with binary search
    fn get(&self, offset: usize) -> Position {
        let line = self
            .lines_offset
            .binary_search_by(|&start| start.cmp(&offset))
            .unwrap_or_else(|x| x - 1);

        let col = offset - self.lines_offset[line];
        Position {
            line: line as u32,
            character: col as u32,
        }
    }

    /// compute a position which is after the last line computed
    fn compute(&mut self, offset: usize) -> Position {
        debug_assert!(
            offset <= self.content.len(),
            "Offset out of bounds (offset : {offset} > {}",
            self.content.len()
        );

        let last_offset = *self
            .lines_offset
            .last()
            .expect("the first line starts at 0");
        let mut line = self.lines_offset.len() - 1;
        let mut col = 0;
        for (k, chr) in (last_offset..).zip(self.content[last_offset..].chars()) {
            if offset > k {
                col += 1;
            }
            if chr == '\n' {
                self.lines_offset.push(k + 1);
                if offset <= k {
                    break;
                }
                line += 1;
                col = 0;
            }
        }
        Position {
            line: line as u32,
            character: col as u32,
        }
    }

    pub fn position(&mut self, offset: usize) -> Position {
        let last_offset = *self
            .lines_offset
            .last()
            .expect("the first line starts at 0");
        match offset.cmp(&last_offset) {
            std::cmp::Ordering::Equal => Position {
                line: (self.lines_offset.len() - 1) as u32,
                character: 0,
            },
            std::cmp::Ordering::Less => self.get(offset),
            std::cmp::Ordering::Greater => self.compute(offset),
        }
    }

    /// get range
    pub fn range(&mut self, span: &Span) -> Range {
        // a `u32` always fits in a `usize` on the targets of the tools
        let start = self.position(span.start() as usize);
        let end = self.position(span.end() as usize);
        Range { start, end }
    }
}
