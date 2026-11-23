use bignum::{BInt, BUint, ParseIntegerError, TryFromIntegerError};

fn uint(s: &str) -> BUint {
    s.parse().unwrap()
}

/// numbers around the limits of the limbs, and a few of many digits
fn samples() -> Vec<BUint> {
    [
        "0",
        "1",
        "7",
        "255",
        "18446744073709551615",
        "18446744073709551616",
        "340282366920938463463374607431768211455",
        "340282366920938463463374607431768211456",
        &"123456789".repeat(30),
        &"9".repeat(200),
    ]
    .map(uint)
    .into()
}

#[test]
fn operators_agree_with_bint() {
    let samples = samples();
    for a in &samples {
        for b in &samples {
            let (x, y) = (BInt::from(a), BInt::from(b));
            assert_eq!(BInt::from(a + b), &x + &y, "{a} + {b}");
            assert_eq!(BInt::from(a * b), &x * &y, "{a} * {b}");
            assert_eq!(BInt::from(a & b), &x & &y, "{a} & {b}");
            assert_eq!(BInt::from(a | b), &x | &y, "{a} | {b}");
            assert_eq!(BInt::from(a ^ b), &x ^ &y, "{a} ^ {b}");
            assert_eq!(BInt::from(a.gcd(b)), x.gcd(&y), "gcd {a} {b}");
            assert_eq!(a.cmp(b), x.cmp(&y), "{a} <=> {b}");
            if a >= b {
                assert_eq!(BInt::from(a - b), &x - &y, "{a} - {b}");
            } else {
                assert_eq!(a.checked_sub(b), None);
            }
            if !b.is_zero() {
                let (q, r) = a.div_rem(b);
                let (xq, xr) = x.div_rem(&y);
                assert_eq!((BInt::from(&q), BInt::from(&r)), (xq, xr), "{a} / {b}");
                assert_eq!((a / b, a % b), (q, r));
            }
        }
    }
}

#[test]
fn shifts_and_power() {
    for a in samples() {
        let x = BInt::from(&a);
        for bits in [0usize, 1, 63, 64, 65, 130] {
            assert_eq!(BInt::from(&a << bits), &x << bits, "{a} << {bits}");
            assert_eq!(BInt::from(&a >> bits), &x >> bits, "{a} >> {bits}");
        }
    }
    assert_eq!(
        uint("3").pow(&uint("200")),
        uint(&3u8.to_string()).pow(&200u8.into())
    );
    assert_eq!(
        BInt::from(uint("12").pow(&uint("40"))),
        BInt::from(12u8).pow(&BInt::from(40u8))
    );
    assert_eq!(uint("0").pow(&uint("0")), BUint::from(1u8));
}

#[test]
fn equal_numbers_are_equal_whatever_their_origin() {
    let big = uint("18446744073709551616");
    assert_eq!(&big - &uint("18446744073709551616"), BUint::from(0u8));
    assert_eq!(&(&big * &big) / &big, big);
    assert!((&big - &big).as_limbs().is_empty());
    assert_eq!(BUint::from(1u128 << 64), big);
    assert_eq!(big, 1u128 << 64);
}

#[test]
fn display_and_parse_round_trip() {
    for a in samples() {
        assert_eq!(a.to_string().parse::<BUint>(), Ok(a.clone()));
    }
    assert_eq!(BUint::from_str_radix("ff", 16), Ok(BUint::from(255u8)));
    assert_eq!("-1".parse::<BUint>(), Err(ParseIntegerError::InvalidDigit));
    assert_eq!("".parse::<BUint>(), Err(ParseIntegerError::Empty));
    assert_eq!(format!("{:>5}", BUint::from(42u8)), "   42");
}

#[test]
fn conversions() {
    assert_eq!(u8::try_from(&uint("255")), Ok(255));
    assert_eq!(u8::try_from(&uint("256")), Err(TryFromIntegerError));
    assert_eq!(BUint::try_from(-1i8), Err(TryFromIntegerError));
    assert_eq!(BUint::try_from(5i64), Ok(BUint::from(5u8)));
    assert_eq!(BUint::try_from(&BInt::from(-3i8)), Err(TryFromIntegerError));
    assert_eq!(BInt::from(BUint::from(300u16)), BInt::from(300u16));
    assert_eq!(&uint("1") + 2u8, uint("3"));
    assert!(uint("5") > 4u8);
}

#[test]
#[should_panic(expected = "attempt to subtract with overflow")]
fn subtraction_below_zero() {
    let _ = uint("1") - uint("2");
}

#[test]
#[should_panic(expected = "division by zero")]
fn division_by_zero() {
    let _ = uint("1") / uint("0");
}
