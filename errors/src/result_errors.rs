use crate::Errors;

pub trait ResultErrors<T> {
    /// both values, or the errors of both, as `Option::zip`
    fn zip<U>(self, other: Result<U, Errors>) -> Result<(T, U), Errors>;
}

impl<T> ResultErrors<T> for Result<T, Errors> {
    fn zip<U>(self, other: Result<U, Errors>) -> Result<(T, U), Errors> {
        match (self, other) {
            (Ok(t), Ok(u)) => Ok((t, u)),
            (Err(e1), Err(e2)) => Err(e1.combine(e2)),
            (Err(e), _) | (_, Err(e)) => Err(e),
        }
    }
}

/// every value, or the errors of all: each result is computed, even after
/// an error
pub fn all<T, C>(results: impl IntoIterator<Item = Result<T, Errors>>) -> Result<C, Errors>
where
    C: FromIterator<T>,
{
    let mut values = Vec::new();
    let mut errors = Errors::default();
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
    use crate::{Error, Message};

    fn error(code: i32) -> Errors {
        Error::new(code, Message::text("error")).into()
    }

    fn codes<T>(result: Result<T, Errors>) -> Vec<i32> {
        result
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|err| err.code())
            .collect()
    }

    #[test]
    fn zip_both_values_or_both_errors() {
        let ok: Result<i32, Errors> = Ok(1);
        assert_eq!(ok.zip(Ok::<_, Errors>(2)).ok(), Some((1, 2)));
        assert_eq!(codes(Err::<i32, _>(error(1)).zip(Ok::<_, Errors>(2))), [1]);
        assert_eq!(
            codes(Err::<i32, _>(error(1)).zip(Err::<i32, _>(error(2)))),
            [1, 2]
        );
    }

    #[test]
    fn all_values_or_every_error() {
        let values: Result<Vec<_>, _> = all([Ok(1), Ok(2)]);
        assert_eq!(values.ok(), Some(vec![1, 2]));
        let failed: Result<Vec<i32>, _> = all([Err(error(1)), Ok(2), Err(error(3))]);
        assert_eq!(codes(failed), [1, 3]);
    }
}
