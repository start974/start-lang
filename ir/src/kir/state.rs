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
