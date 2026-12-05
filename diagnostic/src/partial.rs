//! `Partial`: the result of a pass, a value even with errors, and what builds or consumes it.

// ============================================================================
// Partial
// ============================================================================

/// result of a pass: what it could build, even with errors, and every error
/// it found (each one says how the pass corrected it to go on)
#[must_use]
#[derive(Debug, Default)]
pub struct Partial<T, E> {
    value: T,
    errors: Vec<E>,
}

impl<T, E> Partial<T, E> {
    /// a value at hand, without error
    pub fn ok(value: T) -> Self {
        Partial {
            value,
            errors: Vec::new(),
        }
    }

    /// the default value, with `error`: nothing could be built
    pub fn err(error: E) -> Self
    where
        T: Default,
    {
        Partial {
            value: T::default(),
            errors: vec![error],
        }
    }

    /// no error
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }

    /// the value of a pass that cannot fail; panics if it has an error
    pub fn get(self) -> T {
        assert!(
            self.errors.is_empty(),
            "a pass without error gave {} error(s)",
            self.errors.len()
        );
        self.value
    }

    /// add an error
    pub fn with_error(self, error: E) -> Self {
        self.with_errors([error])
    }

    /// add errors
    pub fn with_errors(mut self, errors: impl IntoIterator<Item = E>) -> Self {
        self.errors.extend(errors);
        self
    }

    /// change the value, keep the errors
    pub fn map<U, F>(self, f: F) -> Partial<U, E>
    where
        F: FnOnce(T) -> U,
    {
        Partial {
            value: f(self.value),
            errors: self.errors,
        }
    }

    /// change each error, keep the value: an error of a pass turned into
    /// the one of the next
    pub fn map_errors<D, F>(self, f: F) -> Partial<T, D>
    where
        F: FnMut(E) -> D,
    {
        Partial {
            value: self.value,
            errors: self.errors.into_iter().map(f).collect(),
        }
    }

    /// go on with the value, even if it has errors: the errors of both, the
    /// first ones first; those of the next pass turned into `E` (`From`)
    pub fn and_then<U, D, F>(self, f: F) -> Partial<U, E>
    where
        F: FnOnce(T) -> Partial<U, D>,
        D: Into<E>,
    {
        let next = f(self.value);
        Partial {
            value: next.value,
            errors: self.errors,
        }
        .with_errors(next.errors.into_iter().map(Into::into))
    }

    /// look at the value, with errors or not (`--debug`, kept by a tool)
    pub fn inspect<F>(self, f: F) -> Self
    where
        F: FnOnce(&T),
    {
        f(&self.value);
        self
    }

    /// both values, and the errors of both
    pub fn zip<U>(self, other: Partial<U, E>) -> Partial<(T, U), E> {
        Partial {
            value: (self.value, other.value),
            errors: self.errors,
        }
        .with_errors(other.errors)
    }
}

// ============================================================================
// From an option
// ============================================================================

/// `Option<T>` → `Partial<T, E>`, as `Option::ok_or_else` for a `Result`: what
/// is missing is an error, with a value to go on with
pub trait OrError<T> {
    /// the value in `Some`, or what `otherwise` gives when there is none: a
    /// value to go on with, and its error
    fn or_error<E>(self, otherwise: impl FnOnce() -> (T, E)) -> Partial<T, E>;
}

impl<T> OrError<T> for Option<T> {
    fn or_error<E>(self, otherwise: impl FnOnce() -> (T, E)) -> Partial<T, E> {
        match self {
            Some(value) => Partial::ok(value),
            None => {
                let (value, error) = otherwise();
                Partial::ok(value).with_error(error)
            }
        }
    }
}

// ============================================================================
// Transpose
// ============================================================================

/// `Option<Partial<T, E>>` → `Partial<Option<T>, E>`, as `Option::transpose` for
/// a `Result`
pub trait Transpose<T, E> {
    /// none without error, or the value in `Some` with its errors
    fn transpose(self) -> Partial<Option<T>, E>;
}

impl<T, E> Transpose<T, E> for Option<Partial<T, E>> {
    fn transpose(self) -> Partial<Option<T>, E> {
        match self {
            Some(partial) => partial.map(Some),
            None => Partial::ok(None),
        }
    }
}

// ============================================================================
// Conversions
// ============================================================================

/// collect the values, and the errors of all
impl<T, C, E> FromIterator<Partial<T, E>> for Partial<C, E>
where
    C: FromIterator<T>,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = Partial<T, E>>,
    {
        let mut errors = Vec::new();
        let value = iter
            .into_iter()
            .map(|partial| {
                errors.extend(partial.errors);
                partial.value
            })
            .collect();
        Partial { value, errors }
    }
}

/// the value and its errors: for a tool that uses the value even with errors
/// (the LSP hovers)
impl<T, E> From<Partial<T, E>> for (T, Vec<E>) {
    fn from(partial: Partial<T, E>) -> Self {
        (partial.value, partial.errors)
    }
}

/// the value if there is no error, else every error: for a pass that does not
/// run on a value with errors (codegen, vm)
impl<T, E> From<Partial<T, E>> for Result<T, Vec<E>> {
    fn from(partial: Partial<T, E>) -> Self {
        if partial.errors.is_empty() {
            Ok(partial.value)
        } else {
            Err(partial.errors)
        }
    }
}

/// the errors alone, the value dropped
impl<T, E> From<Partial<T, E>> for Vec<E> {
    fn from(partial: Partial<T, E>) -> Self {
        partial.errors
    }
}

/// the value by reference (`partial.as_ref()`), the errors left aside
impl<T, E> AsRef<T> for Partial<T, E> {
    fn as_ref(&self) -> &T {
        &self.value
    }
}

/// the errors by reference (`AsRef::<[E]>::as_ref(&partial)`), the value left
/// aside
impl<T, E> AsRef<[E]> for Partial<T, E> {
    fn as_ref(&self) -> &[E] {
        &self.errors
    }
}
