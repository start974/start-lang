//! `ResultErrors`, `all`

use diagnostic::{ResultErrors, all};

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
