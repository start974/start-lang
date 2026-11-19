//! `Partial`, `Transpose`

use diagnostic::{Partial, Transpose};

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

#[test]
fn map_errors_turns_each_error_value_kept() {
    let partial = Partial::ok('v')
        .with_errors([error(1), error(2)])
        .map_errors(|e| e * 10);
    assert_eq!(partial.value, 'v');
    assert_eq!(codes(&partial), [10, 20]);
}

#[test]
fn into_pair_the_value_and_its_errors() {
    let (value, errors) = Partial::ok(3).with_error(error(1)).into_pair();
    assert_eq!((value, errors), (3, vec![1]));
}
