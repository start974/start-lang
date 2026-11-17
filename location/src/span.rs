use std::ops::Add;

/// positions in bytes of a source, as `u32`: half the size of `usize` in
/// every node (`u16` saves nothing more, the nodes are aligned on 8 bytes)
// shortcut: a source is at most 4 GiB, an error of the tools if one ever is larger
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

pub trait Spanned {
    /// get span
    fn span(&self) -> Span;
}

pub trait SpannedSet: Sized {
    /// set span
    fn set_span(&mut self, span: Span);

    /// with span
    fn with_span(mut self, span: Span) -> Self {
        self.set_span(span);
        self
    }
}

// ============================================================================
// Test
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TestSpanned(Span);

    impl Spanned for TestSpanned {
        fn span(&self) -> Span {
            self.0
        }
    }

    impl SpannedSet for TestSpanned {
        fn set_span(&mut self, span: Span) {
            self.0 = span
        }
    }

    #[test]
    fn union() {
        let span1 = Span::new(1, 5);
        let span2 = Span::new(3, 7);
        let union = span1 + span2;
        assert_eq!(union, Span::new(1, 7));
    }

    #[test]
    fn spanned_trait() {
        let span0 = Span::new(4, 8);
        let mut spanned = TestSpanned(span0);
        assert_eq!(spanned.span(), span0);

        let span1 = Span::new(0, 2);
        spanned.set_span(span1);
        assert_eq!(spanned.span(), span1);

        let span2 = Span::new(5, 10);
        assert_eq!(spanned.with_span(span2).span(), span2);
    }
}
