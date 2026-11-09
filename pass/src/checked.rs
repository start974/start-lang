//! What a pass gives back: its value `Checked`, built without any error, or
//! every error it found.

use errors::{Error, Errors};
use pp::{Pretty, Theme};
use std::ops::Deref;

// ============================================================================
// Checked
// ============================================================================

/// a value its pass built without any error; only `check`, private to this
/// crate, makes one: outside, a `Checked` comes only from a pass that
/// succeeded, so a pass that takes one runs only after the passes before it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked<T>(T);

impl<T> Checked<T> {
    /// the value
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> AsRef<T> for Checked<T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}

impl<T> Deref for Checked<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

/// result of a pass: its value `Checked`, or every error
pub type CheckedResult<T> = Result<Checked<T>, Errors>;

// ============================================================================
// Building
// ============================================================================

/// the value of a pass, `Checked`, or its errors
pub(crate) fn check<T>(result: Result<T, Errors>) -> CheckedResult<T> {
    result.map(Checked)
}

/// `check`, and print the value on stdout if `debug` and there is no error
/// (`startlang run --debug`)
pub(crate) fn check_debug<T>(result: Result<T, Errors>, debug: bool) -> CheckedResult<T>
where
    T: Pretty,
{
    let checked = check(result);
    if let (true, Ok(value)) = (debug, &checked) {
        println!("{}", value.make_string(&Theme::colored()));
    }
    checked
}

/// `value`, or `errors` if there is any
#[deprecated(note = "write the `if errors.is_empty()` in the pass")]
pub(crate) fn unless<T>(value: T, errors: impl IntoIterator<Item = Error>) -> Result<T, Errors> {
    let errors: Errors = errors.into_iter().collect();
    if errors.is_empty() {
        Ok(value)
    } else {
        Err(errors)
    }
}

/// every value, or the errors of all: each result is computed, even after
/// an error
pub(crate) fn all<T, C>(results: impl IntoIterator<Item = Result<T, Errors>>) -> Result<C, Errors>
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
    // shortcut: `all` still goes through `unless`, until it is removed
    #[allow(deprecated)]
    unless(values.into_iter().collect(), errors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use errors::Message;

    fn error(code: i32) -> Error {
        Error::new(code, Message::text("error"))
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
    fn checked_without_error() {
        let checked = check::<_>(Ok("value"));
        assert_eq!(checked.as_deref().copied().ok(), Some("value"));
        assert_eq!(checked.ok().map(Checked::into_inner), Some("value"));
        let failed: Result<ir::pir::File, Errors> = Err(error(1).into());
        assert!(check_debug(failed, true).is_err());
    }

    #[test]
    #[allow(deprecated)]
    fn unless_an_error() {
        assert_eq!(unless(1, []).ok(), Some(1));
        assert_eq!(codes(unless(1, [error(1), error(2)])), [1, 2]);
    }

    #[test]
    fn all_values_or_every_error() {
        let values: Result<Vec<_>, _> = all([Ok(1), Ok(2)]);
        assert_eq!(values.ok(), Some(vec![1, 2]));
        let failed: Result<Vec<i32>, _> = all([Err(error(1).into()), Ok(2), Err(error(3).into())]);
        assert_eq!(codes(failed), [1, 3]);
    }
}
