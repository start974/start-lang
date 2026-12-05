//! Where a definition is: declared, then defined once.

// ============================================================================
// State
// ============================================================================

/// where a definition is: declared, then defined (by `T`, its body or its
/// type), once
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum State<T> {
    Declared,
    Defined(T),
}

impl<T> State<T> {
    /// defined by `value`; panics if it is not declared only
    pub(super) fn define(&mut self, value: T) {
        assert!(self.is_pending(), "a definition defined once");
        *self = State::Defined(value);
    }

    /// defined again by `value`; panics if it is not defined
    pub(super) fn redefine(&mut self, value: T) {
        assert!(
            !self.is_pending(),
            "a definition defined to be defined again"
        );
        *self = State::Defined(value);
    }

    /// declared only: not defined
    pub(super) fn is_pending(&self) -> bool {
        matches!(self, State::Declared)
    }

    /// what it is defined by; panics if it is declared only (a bug of the
    /// caller: a module is read once built)
    pub(super) fn get(&self) -> &T {
        match self {
            State::Defined(value) => value,
            State::Declared => panic!("a definition defined"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_then_defined_once() {
        let mut state = State::Declared;
        assert!(state.is_pending());
        state.define(1);
        assert!(!state.is_pending());
        assert_eq!(state.get(), &1);
    }

    #[test]
    #[should_panic(expected = "a definition defined once")]
    fn defined_twice() {
        let mut state = State::Declared;
        state.define(1);
        state.define(2);
    }

    #[test]
    #[should_panic(expected = "a definition defined")]
    fn read_while_declared_only() {
        State::<i32>::Declared.get();
    }
}
