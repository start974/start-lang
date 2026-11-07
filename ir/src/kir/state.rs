/// where a definition is: declared, then defined (by `T`, its body or its
/// type) or left out, once
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum State<T> {
    Declared,
    Defined(T),
    /// it has an error (reported): the definition keeps its id, its uses
    /// fail without an error of their own
    LeftOut,
}

impl<T> State<T> {
    /// defined by `value`; panics if it is not declared only
    pub(super) fn define(&mut self, value: T) {
        self.finish(State::Defined(value));
    }

    /// left out; panics if it is not declared only
    pub(super) fn leave_out(&mut self) {
        self.finish(State::LeftOut);
    }

    fn finish(&mut self, state: State<T>) {
        assert!(self.is_pending(), "a definition defined once");
        *self = state;
    }

    /// declared only: neither defined nor left out
    pub(super) fn is_pending(&self) -> bool {
        matches!(self, State::Declared)
    }

    /// what it is defined by, none when declared only or left out
    pub(super) fn get(&self) -> Option<&T> {
        match self {
            State::Defined(value) => Some(value),
            State::Declared | State::LeftOut => None,
        }
    }
}
