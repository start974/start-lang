//! `Span`: a place in a source, in bytes.

use std::ops::Add;

// ============================================================================
// Span
// ============================================================================

/// positions in bytes of a source, as `u32`: half the size of `usize` in
/// every node (`u16` saves nothing more, the nodes are aligned on 8 bytes)
// shortcut: a source is at most 4 GiB, an error of the tools if one ever is
// larger
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Span(u32, u32);

impl Span {
    /// new span
    pub fn new(start: u32, end: u32) -> Self {
        Self(start, end)
    }

    /// start position
    pub fn start(self) -> u32 {
        self.0
    }

    /// end position
    pub fn end(self) -> u32 {
        self.1
    }
}

// ============================================================================
// Union
// ============================================================================

/// union of spans: from the first start to the last end
impl Add for Span {
    type Output = Span;

    fn add(self, other: Span) -> Span {
        Span(
            std::cmp::min(self.start(), other.start()),
            std::cmp::max(self.end(), other.end()),
        )
    }
}
