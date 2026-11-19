/// result of a pass: what it could build, even with errors, and every error
/// it found (each one says how the pass corrected it to go on)
#[must_use]
#[derive(Debug, Default)]
pub struct Partial<T, E> {
    pub value: T,
    pub errors: Vec<E>,
}

impl<T, E> Partial<T, E> {
    /// a value at hand, without error
    pub fn ok(value: T) -> Self {
        Partial {
            value,
            errors: Vec::new(),
        }
    }

    /// no error
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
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
    /// the value if there is no error, else every error: for a pass that
    /// does not run on a value with errors (codegen, vm)
    pub fn into_result(self) -> Result<T, Vec<E>> {
        if self.is_ok() {
            Ok(self.value)
        } else {
            Err(self.errors.into_iter().collect())
        }
    }

    /// the value and its errors: for a tool that uses the value even with
    /// errors (the LSP hovers)
    pub fn into_pair(self) -> (T, Vec<E>) {
        (self.value, self.errors.into_iter().collect())
    }
}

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
