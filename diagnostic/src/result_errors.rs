//! Results whose error is a list of errors: combined, and gathered from many.

// ============================================================================
// Result Errors
// ============================================================================

/// a result whose error is the list of the errors of a pass
pub trait ResultErrors<T, E> {
    /// both values, or the errors of both, as `Option::zip`
    fn zip<U>(self, other: Result<U, Vec<E>>) -> Result<(T, U), Vec<E>>;

    /// as `and_then`, the errors of the next pass turned into `E` (`From`)
    fn then<U, D, F>(self, f: F) -> Result<U, Vec<E>>
    where
        F: FnOnce(T) -> Result<U, Vec<D>>,
        D: Into<E>;
}

// ============================================================================
// Implementation
// ============================================================================

impl<T, E> ResultErrors<T, E> for Result<T, Vec<E>> {
    fn then<U, D, F>(self, f: F) -> Result<U, Vec<E>>
    where
        F: FnOnce(T) -> Result<U, Vec<D>>,
        D: Into<E>,
    {
        f(self?).map_err(|errs| errs.into_iter().map(Into::into).collect())
    }

    fn zip<U>(self, other: Result<U, Vec<E>>) -> Result<(T, U), Vec<E>> {
        match (self, other) {
            (Ok(t), Ok(u)) => Ok((t, u)),
            (Err(mut e1), Err(e2)) => {
                e1.extend(e2);
                Err(e1)
            }
            (Err(e), _) | (_, Err(e)) => Err(e),
        }
    }
}

// ============================================================================
// All
// ============================================================================

/// every value, or the errors of all: each result is computed, even after
/// an error
pub fn all<T, C, E>(results: impl IntoIterator<Item = Result<T, Vec<E>>>) -> Result<C, Vec<E>>
where
    C: FromIterator<T>,
{
    let mut values = Vec::new();
    let mut errors = Vec::new();
    for result in results {
        match result {
            Ok(value) => values.push(value),
            Err(errs) => errors.extend(errs),
        }
    }
    if errors.is_empty() {
        Ok(values.into_iter().collect())
    } else {
        Err(errors)
    }
}
