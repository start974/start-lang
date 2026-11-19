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

#[cfg(test)]
mod tests {
    use super::*;

    /// an error: its code alone
    fn error(code: i32) -> i32 {
        code
    }

    fn codes<T>(partial: &Partial<T, i32>) -> Vec<i32> {
        partial.errors.clone()
    }

    #[test]
    fn value_kept_with_errors() {
        let partial = Partial::ok(vec![1, 2]).with_error(error(1));
        assert!(!partial.is_ok());
        assert_eq!(partial.value, [1, 2]);
        assert_eq!(partial.into_result().map_err(|e| e.len()), Err(1));
    }

    #[test]
    fn ok_without_error() {
        let partial: Partial<_, i32> = Partial::ok("value");
        assert!(partial.is_ok());
        assert_eq!(partial.into_result().ok(), Some("value"));
    }

    #[test]
    fn map_keeps_errors() {
        let partial = Partial::ok(2).with_error(error(1)).map(|n| n * 10);
        assert_eq!(partial.value, 20);
        assert_eq!(codes(&partial), [1]);
    }

    #[test]
    fn and_then_goes_on_and_keeps_all_errors_in_order() {
        let partial = Partial::ok(2)
            .with_error(error(1))
            .and_then(|n| Partial::ok(n + 1).with_error(error(2)));
        assert_eq!(partial.value, 3);
        assert_eq!(codes(&partial), [1, 2]);
    }

    #[test]
    fn inspect_sees_the_value_with_errors() {
        let mut seen = 0;
        let partial = Partial::ok(4).with_error(error(1)).inspect(|n| seen = *n);
        assert_eq!((seen, codes(&partial)), (4, vec![1]));
    }

    #[test]
    fn transpose_an_option() {
        let some = Some(Partial::ok(1).with_error(error(1))).transpose();
        assert_eq!((some.value, codes(&some)), (Some(1), vec![1]));
        let none = None::<Partial<i32, i32>>.transpose();
        assert_eq!((none.value, none.is_ok()), (None, true));
    }

    #[test]
    fn zip_both() {
        let partial = Partial::ok('a')
            .with_error(error(1))
            .zip(Partial::ok(1).with_errors([error(2), error(3)]));
        assert_eq!(partial.value, ('a', 1));
        assert_eq!(codes(&partial), [1, 2, 3]);
    }

    #[test]
    fn collect_values_and_errors() {
        let partial: Partial<Vec<_>, i32> = (1..=3)
            .map(|n| match n % 2 {
                0 => Partial::ok(n).with_error(error(n)),
                _ => Partial::ok(n),
            })
            .collect();
        assert_eq!(partial.value, [1, 2, 3]);
        assert_eq!(codes(&partial), [2]);
    }
}
