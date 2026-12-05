//! `Partial`, `Transpose`, `OrError`

use diagnostic::{OrError, Partial, Transpose};

/// an error: its code alone
fn error(code: i32) -> i32 {
    code
}

#[test]
fn value_kept_with_errors() {
    let partial = Partial::ok(vec![1, 2]).with_error(error(1));
    assert!(!partial.is_ok());
    let pair: (_, Vec<_>) = partial.into();
    assert_eq!(pair, (vec![1, 2], vec![1]));
}

#[test]
fn ok_without_error() {
    let partial: Partial<_, i32> = Partial::ok("value");
    assert!(partial.is_ok());
    assert_eq!(Result::from(partial).ok(), Some("value"));
}

#[test]
fn get_the_value_without_error() {
    let partial: Partial<_, i32> = Partial::ok("value");
    assert_eq!(partial.get(), "value");
}

#[test]
#[should_panic(expected = "gave 2 error(s)")]
fn get_panics_with_an_error() {
    let partial = Partial::ok("value").with_errors([error(1), error(2)]);
    partial.get();
}

#[test]
fn map_keeps_errors() {
    let partial = Partial::ok(2).with_error(error(1)).map(|n| n * 10);
    let pair: (_, Vec<_>) = partial.into();
    assert_eq!(pair, (20, vec![1]));
}

#[test]
fn and_then_goes_on_and_keeps_all_errors_in_order() {
    let partial = Partial::ok(2)
        .with_error(error(1))
        .and_then(|n| Partial::ok(n + 1).with_error(error(2)));
    let pair: (_, Vec<_>) = partial.into();
    assert_eq!(pair, (3, vec![1, 2]));
}

#[test]
fn inspect_sees_the_value_with_errors() {
    let mut seen = 0;
    let partial = Partial::ok(4).with_error(error(1)).inspect(|n| seen = *n);
    assert_eq!((seen, Vec::from(partial)), (4, vec![1]));
}

#[test]
fn transpose_an_option() {
    let some = Some(Partial::ok(1).with_error(error(1))).transpose();
    let pair: (_, Vec<_>) = some.into();
    assert_eq!(pair, (Some(1), vec![1]));
    let none = None::<Partial<i32, i32>>.transpose();
    let pair: (_, Vec<_>) = none.into();
    assert_eq!(pair, (None, vec![]));
}

#[test]
fn zip_both() {
    let partial = Partial::ok('a')
        .with_error(error(1))
        .zip(Partial::ok(1).with_errors([error(2), error(3)]));
    let pair: (_, Vec<_>) = partial.into();
    assert_eq!(pair, (('a', 1), vec![1, 2, 3]));
}

#[test]
fn collect_values_and_errors() {
    let partial: Partial<Vec<_>, i32> = (1..=3)
        .map(|n| match n % 2 {
            0 => Partial::ok(n).with_error(error(n)),
            _ => Partial::ok(n),
        })
        .collect();
    let pair: (_, Vec<_>) = partial.into();
    assert_eq!(pair, (vec![1, 2, 3], vec![2]));
}

#[test]
fn map_errors_turns_each_error_value_kept() {
    let partial = Partial::ok('v')
        .with_errors([error(1), error(2)])
        .map_errors(|e| e * 10);
    let pair: (_, Vec<_>) = partial.into();
    assert_eq!(pair, ('v', vec![10, 20]));
}

#[test]
fn into_a_pair_the_value_and_its_errors() {
    let (value, errors): (_, Vec<_>) = Partial::ok(3).with_error(error(1)).into();
    assert_eq!((value, errors), (3, vec![1]));
}

#[test]
fn err_is_the_default_value_with_its_error() {
    let partial: Partial<Vec<u8>, i32> = Partial::err(error(7));
    let pair: (_, Vec<_>) = partial.into();
    assert_eq!(pair, (vec![], vec![7]));
}

#[test]
fn or_error_keeps_a_value_and_gives_the_fallback_with_its_error_otherwise() {
    let some: Partial<_, i32> = Some("value").or_error(|| ("fallback", error(1)));
    assert!(some.is_ok());
    assert_eq!(some.get(), "value");
    let none = None.or_error(|| ("fallback", error(1)));
    let pair: (_, Vec<_>) = none.into();
    assert_eq!(pair, ("fallback", vec![1]));
}
