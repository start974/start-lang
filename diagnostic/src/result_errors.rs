pub trait ResultErrors<T, E> {
    /// both values, or the errors of both, as `Option::zip`
    fn zip<U>(self, other: Result<U, Vec<E>>) -> Result<(T, U), Vec<E>>;

    /// as `and_then`, the errors of the next pass turned into `E` (`From`)
    fn then<U, D, F>(self, f: F) -> Result<U, Vec<E>>
    where
        F: FnOnce(T) -> Result<U, Vec<D>>,
        D: Into<E>;
}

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

#[cfg(test)]
mod tests {
    use super::*;

    /// an error: its code alone
    fn error(code: i32) -> Vec<i32> {
        vec![code]
    }

    fn codes<T>(result: Result<T, Vec<i32>>) -> Vec<i32> {
        result.err().unwrap_or_default()
    }

    #[test]
    fn zip_both_values_or_both_errors() {
        let ok: Result<i32, Vec<i32>> = Ok(1);
        assert_eq!(ok.zip(Ok::<_, Vec<i32>>(2)).ok(), Some((1, 2)));
        assert_eq!(
            codes(Err::<i32, _>(error(1)).zip(Ok::<_, Vec<i32>>(2))),
            [1]
        );
        assert_eq!(
            codes(Err::<i32, _>(error(1)).zip(Err::<i32, _>(error(2)))),
            [1, 2]
        );
    }

    #[test]
    fn then_turns_the_errors_of_the_next_into_its_own() {
        let next = |n: i32| Err::<i32, _>(vec![n as i8]);
        assert_eq!(codes(Ok::<_, Vec<i32>>(3).then(next)), [3]);
        assert_eq!(codes(Err::<i32, _>(error(1)).then(next)), [1]);
    }

    #[test]
    fn all_values_or_every_error() {
        let values: Result<Vec<_>, Vec<i32>> = all([Ok(1), Ok(2)]);
        assert_eq!(values.ok(), Some(vec![1, 2]));
        let failed: Result<Vec<i32>, _> = all([Err(error(1)), Ok(2), Err(error(3))]);
        assert_eq!(codes(failed), [1, 3]);
    }
}
