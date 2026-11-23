use bignum::{Integer, ParseIntegerError, TryFromIntegerError};

fn int(s: &str) -> Integer {
    s.parse().unwrap()
}

#[test]
fn size_and_sign() {
    assert_eq!(int("255").as_bytes(), [-1, 0]);
    assert_eq!(int("127").size(), 1);
    assert_eq!(int("256").size(), 2);
    assert_eq!(int("0").size(), 1);
    assert_eq!(int("-128").as_bytes(), [-128]);
    assert_eq!(int("-129").as_bytes(), [0x7F, -1]);
    assert!(int("-1").is_negative());
    assert!(!int("1").is_negative());
    assert_eq!(Integer::from(128i32).size(), 2); // 0x80 0x00, sign byte
    assert_eq!(Integer::from(-1i64).as_bytes(), [-1]);
    assert_eq!(Integer::from(0xFFFFu16).size(), 3);
}

#[test]
fn conversions() {
    assert_eq!(u8::try_from(&int("255")), Ok(255));
    assert_eq!(u8::try_from(&int("256")), Err(TryFromIntegerError));
    assert_eq!(u8::try_from(&int("-1")), Err(TryFromIntegerError));
    assert_eq!(i8::try_from(&int("255")), Err(TryFromIntegerError));
    assert_eq!(i8::try_from(&int("-128")), Ok(-128));
    assert_eq!(i8::try_from(&int("-129")), Err(TryFromIntegerError));
    assert_eq!(i64::try_from(&int("-129")), Ok(-129));
    assert_eq!(u16::try_from(&Integer::from(300i32)), Ok(300));
    assert_eq!(u128::try_from(&int(&u128::MAX.to_string())), Ok(u128::MAX));
    assert_eq!(i128::try_from(&int(&i128::MIN.to_string())), Ok(i128::MIN));
    assert!(u128::try_from(&int("340282366920938463463374607431768211456")).is_err());
}

#[test]
fn parsing() {
    assert_eq!(Integer::from_str_radix("ff", 16), Ok(Integer::from(255u8)));
    assert_eq!(
        Integer::from_str_radix("-ff", 16),
        Ok(Integer::from(-255i16))
    );
    assert_eq!(int("-0").as_bytes(), [0]);
    assert_eq!("".parse::<Integer>(), Err(ParseIntegerError::Empty));
    assert_eq!("-".parse::<Integer>(), Err(ParseIntegerError::Empty));
    assert_eq!(
        "1a".parse::<Integer>(),
        Err(ParseIntegerError::InvalidDigit)
    );
}

#[test]
fn arithmetic() {
    let values = [
        0i128,
        1,
        -1,
        127,
        128,
        -128,
        -129,
        255,
        256,
        65535,
        -65536,
        1 << 70,
        -(1 << 70),
    ];
    for &a in &values {
        assert_eq!(i128::try_from(&-&Integer::from(a)), Ok(-a));
        for &b in &values {
            let (x, y) = (Integer::from(a), Integer::from(b));
            assert_eq!(i128::try_from(&(&x + &y)), Ok(a + b), "{a} + {b}");
            if let Some(p) = a.checked_mul(b) {
                assert_eq!(i128::try_from(&(&x * &y)), Ok(p), "{a} * {b}");
            }
        }
    }
}

/// products big enough for Karatsuba (1000 digits are 52 limbs of 64 bits)
#[test]
fn big_multiplication() {
    let nines = "9".repeat(1000);
    let square = format!("{}8{}1", "9".repeat(999), "0".repeat(999));
    assert_eq!(&int(&nines) * &int(&nines), int(&square));
    assert_eq!(
        &int(&nines) * &int(&format!("-{nines}")),
        int(&format!("-{square}"))
    );
    let shifted = format!("1{}", "0".repeat(700)); // 37 limbs, unbalanced
    assert_eq!(
        &int(&nines) * &int(&shifted),
        int(&format!("{nines}{}", "0".repeat(700)))
    );
}

#[test]
fn subtraction_and_division() {
    let values = [
        0i128,
        1,
        -1,
        7,
        -7,
        127,
        128,
        -128,
        255,
        256,
        65535,
        -65536,
        1 << 70,
        -(1 << 70) + 3,
    ];
    for &a in &values {
        for &b in &values {
            let (x, y) = (Integer::from(a), Integer::from(b));
            assert_eq!(i128::try_from(&(&x - &y)), Ok(a - b), "{a} - {b}");
            assert_eq!((x < y), a < b, "{a} < {b}");
            if b != 0 {
                assert_eq!(i128::try_from(&(&x / &y)), Ok(a / b), "{a} / {b}");
                assert_eq!(i128::try_from(&(&x % &y)), Ok(a % b), "{a} % {b}");
            }
        }
    }
}

#[test]
#[should_panic(expected = "division by zero")]
fn division_by_zero() {
    let _ = &int("1") / &int("0");
}

/// quotients of 2, 40 and 85 bytes: the long division and Newton
#[test]
fn big_division() {
    let remainder = int(&"5".repeat(50));
    for (x, y) in [
        ("123456789".repeat(40), "9876543210".repeat(12)),
        ("7".repeat(100), "3".repeat(60)),
        ("9".repeat(500), "987654321".repeat(12)),
    ] {
        let (x, y) = (int(&x), int(&y));
        let a = &(&x * &y) + &remainder;
        assert_eq!(a.div_rem(&y), (x.clone(), remainder.clone()));
        assert_eq!((-&a).div_rem(&y), (-&x, -&remainder));
    }
}

#[test]
fn bit_operators_and_owned_forms() {
    let values = [
        0i128,
        1,
        -1,
        5,
        -6,
        127,
        -128,
        255,
        -256,
        1 << 70,
        -(1 << 70) - 1,
    ];
    for &a in &values {
        let x = Integer::from(a);
        assert_eq!(i128::try_from(&!&x), Ok(!a), "!{a}");
        assert_eq!(i128::try_from(&-x.clone()), Ok(-a));
        for bits in [0, 1, 3, 8, 13, 16, 40] {
            assert_eq!(
                i128::try_from(&(&x >> bits)),
                Ok(a >> bits),
                "{a} >> {bits}"
            );
            assert_eq!(
                i128::try_from(&(&x << bits)),
                Ok(a << bits),
                "{a} << {bits}"
            );
        }
        for &b in &values {
            let y = Integer::from(b);
            assert_eq!(i128::try_from(&(&x & &y)), Ok(a & b), "{a} & {b}");
            assert_eq!(i128::try_from(&(&x | &y)), Ok(a | b), "{a} | {b}");
            assert_eq!(i128::try_from(&(&x ^ &y)), Ok(a ^ b), "{a} ^ {b}");
        }
    }
    let mut n = Integer::from(6u8);
    n += Integer::from(4u8);
    n *= &Integer::from(3u8);
    n -= Integer::from(5u8);
    n /= Integer::from(5u8);
    n %= Integer::from(4u8);
    n <<= 4;
    n >>= 1;
    assert_eq!(u8::try_from(&n), Ok(8));
    assert_eq!(
        u8::try_from(&(Integer::from(2u8) + Integer::from(3u8))),
        Ok(5)
    );
}

#[test]
fn power() {
    for (a, e) in [
        (0i128, 0u32),
        (0, 5),
        (1, 100),
        (-1, 7),
        (2, 100),
        (-3, 5),
        (10, 30),
        (7, 1),
    ] {
        let expected = a.pow(e);
        assert_eq!(
            i128::try_from(&Integer::from(a).pow(&Integer::from(e))),
            Ok(expected),
            "{a}^{e}"
        );
    }
    assert_eq!(
        int("10").pow(&int("200")),
        int(&format!("1{}", "0".repeat(200)))
    );
}

#[test]
#[should_panic(expected = "negative exponent")]
fn negative_exponent() {
    let _ = int("2").pow(&int("-1"));
}

#[test]
fn display() {
    for s in [
        "0",
        "7",
        "-7",
        "10000000000000000000",
        "-9999999999999999999",
        &"9".repeat(400),
        &format!("-1{}", "0".repeat(60)),
    ] {
        assert_eq!(int(s).to_string(), s);
    }
    assert_eq!(
        format!("[{:>5}] [{:<5}] [{:+}]", int("-42"), int("42"), int("42")),
        "[  -42] [42   ] [+42]"
    );
}

#[test]
fn primitives() {
    let mut x = int("100");
    assert_eq!(&x + 1u8, int("101"));
    assert_eq!(&x - 200i16, int("-100"));
    assert_eq!(x.clone() * -2i64, int("-200"));
    assert_eq!(&x / 7usize, int("14"));
    assert_eq!(&x % 7u128, int("2"));
    assert_eq!(&x & 0x0Fu8, int("4"));
    x += 5u32;
    x *= 2i8;
    assert_eq!(x, 210u8);
    assert!(x > 209 && x < 211i128 && x != -210);
}

#[test]
fn shifts_by_other_types() {
    let x = int("5");
    assert_eq!(&x << 3u8, int("40"));
    assert_eq!(&x << 3i64, int("40"));
    assert_eq!(&x << int("3"), int("40"));
    assert_eq!(&int("40") >> &int("3"), x);
    let mut y = int("-9");
    y >>= 1u16;
    assert_eq!(y, -5);
}

#[test]
#[should_panic(expected = "invalid shift amount")]
fn negative_shift() {
    let _ = &int("1") << -1;
}

#[test]
fn zero_and_gcd() {
    assert!(int("0").is_zero() && int("-0").is_zero() && !int("1").is_zero());
    assert_eq!(int("12").gcd(&int("-18")), int("6"));
    assert_eq!(int("0").gcd(&int("0")), int("0"));
    assert_eq!(int("0").gcd(&int("-5")), int("5"));
    let (a, b) = (int(&"7".repeat(60)), int(&"3".repeat(45)));
    let g = int(&"1".repeat(15));
    assert_eq!(a.gcd(&b), a.gcd(&b).abs());
    assert_eq!(&(&a * &g).gcd(&(&b * &g)), &(&a.gcd(&b) * &g));
}

/// zero is the single byte `0`, whatever the way it is made
#[test]
#[allow(clippy::erasing_op)] // `x * 0` is the point
fn zero_is_unique() {
    let big = int(&"7".repeat(100));
    let neg = -&big;
    let zeros = [
        int("0"),
        int("-0"),
        Integer::from(0u64),
        Integer::from(0i128),
        &big - &big,
        &big + &neg,
        &big * 0u8,
        &int("0") * &big,
        &big % &big,
        &int("0") / &big,
        &big & 0u8,
        &big & &!&big,
        &big ^ &big,
        &big >> 10_000usize,
        &int("0") << 1000usize,
        &int("5") >> 3usize,
        -&int("0"),
        !&int("-1"),
        big.gcd(&Integer::from(0u8)) - &big,
        int("0").pow(&int("5")),
        &neg.abs() + &neg,
        &(&big * &big) / &(&big * &big) - 1u8,
        &int("-1") >> 100usize,
    ];
    for (i, z) in zeros.iter().enumerate() {
        // the last one is -1, not 0
        let expected = if i == zeros.len() - 1 { [-1i8] } else { [0] };
        assert_eq!(z.as_bytes(), expected, "zero number {i}");
    }
    assert!(Integer::from(vec![0i8, 0, 0]).is_zero());
}

#[test]
fn from_limbs() {
    assert_eq!([0xFFFFu16].into_iter().collect::<Integer>(), int("-1"));
    assert_eq!(
        [0xFFFFu16, 0].into_iter().collect::<Integer>(),
        int("65535")
    );
    assert_eq!(
        [0u32, 1].into_iter().collect::<Integer>(),
        int("4294967296")
    );
    assert_eq!(
        [u64::MAX, 0].into_iter().collect::<Integer>(),
        Integer::from(u64::MAX)
    );
    assert_eq!([-2i64].into_iter().collect::<Integer>(), int("-2"));
    assert_eq!([1u8, 0, 0, 0].into_iter().collect::<Integer>(), int("1"));
    assert_eq!(Vec::<u8>::new().into_iter().collect::<Integer>(), int("0"));
    assert_eq!(Integer::from(Vec::<i8>::new()), int("0"));
}

/// a pseudo-random number of `len` bytes (a linear congruential generator),
/// with limbs often full of ones or zeros, the cases of the long division
fn random(seed: &mut u64, len: usize) -> Integer {
    let bytes = (0..len).map(|_| {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        match *seed >> 61 {
            0 => 0,
            1 => 0xFF,
            _ => (*seed >> 33) as u8,
        }
    });
    let mut bytes: Vec<u8> = bytes.collect();
    bytes.push(0); // positive
    bytes.into_iter().collect()
}

#[test]
fn division_identity() {
    let mut seed = 7;
    for n in [1, 7, 8, 9, 16, 17, 24, 40, 100, 300, 600] {
        for m in [1, 2, 8, 9, 15, 16, 17, 40, 250] {
            let (a, b) = (random(&mut seed, n), random(&mut seed, m));
            if b.is_zero() {
                continue;
            }
            let (q, r) = a.div_rem(&b);
            assert_eq!(&(&q * &b) + &r, a, "{n} bytes / {m} bytes");
            assert!(!r.is_negative() && r < b, "{n} bytes / {m} bytes");
        }
    }
}

#[test]
fn big_numbers_round_trip() {
    let x = int(&"123456789".repeat(300));
    let y = int(&"987654321".repeat(110));
    let r = int(&"5".repeat(500));
    let a = &(&x * &y) + &r;
    assert_eq!(a.div_rem(&y), (x.clone(), r));
    assert_eq!(x.to_string(), "123456789".repeat(300));
}

#[test]
fn into_limbs() {
    assert_eq!(int("255").limbs::<u8>().collect::<Vec<_>>(), [255, 0]);
    assert_eq!(int("255").limbs::<i8>().collect::<Vec<_>>(), [-1, 0]);
    assert_eq!(int("65535").limbs::<u16>().collect::<Vec<_>>(), [0xFFFF, 0]);
    assert_eq!(int("-1").limbs::<u32>().collect::<Vec<_>>(), [u32::MAX]);
    assert_eq!(int("-2").limbs::<i64>().collect::<Vec<_>>(), [-2]);
    assert_eq!(int("0").limbs::<u64>().collect::<Vec<_>>(), [0]);
    let limbs: Vec<u128> = int("340282366920938463463374607431768211456")
        .limbs()
        .collect();
    assert_eq!(limbs, [0, 1]);
    for s in [
        "0",
        "1",
        "-1",
        "255",
        "-256",
        "70000",
        &"9".repeat(60),
        &format!("-{}", "7".repeat(60)),
    ] {
        let n = int(s);
        assert_eq!(n.limbs::<u8>().collect::<Integer>(), n);
        assert_eq!(n.limbs::<i16>().collect::<Integer>(), n);
        assert_eq!(n.limbs::<u32>().collect::<Integer>(), n);
        assert_eq!(n.limbs::<i64>().collect::<Integer>(), n);
        assert_eq!(n.limbs::<usize>().collect::<Integer>(), n);
    }
}

/// numbers split by the display, with zeros at the edges of the parts
#[test]
fn display_of_big_numbers() {
    for zeros in [18, 19, 38, 600, 1200, 5000, 20000] {
        let power = format!("1{}", "0".repeat(zeros));
        assert_eq!(int(&power).to_string(), power);
        assert_eq!((-int(&power)).to_string(), format!("-{power}"));
        let below = "9".repeat(zeros);
        assert_eq!(int(&below).to_string(), below);
        let above = format!("1{}1", "0".repeat(zeros));
        assert_eq!(int(&above).to_string(), above);
    }
    let mixed: String = (0..9000)
        .map(|i| ["0", "0", "0", "7", "9", "1"][i * i % 6])
        .collect();
    let mixed = format!("5{mixed}");
    assert_eq!(int(&mixed).to_string(), mixed);
}

#[test]
fn limb_edges() {
    let edges: Vec<i128> = [0u32, 1, 7, 8, 9, 31, 32, 33, 63, 64, 65, 100]
        .into_iter()
        .flat_map(|bits| {
            let p = 1i128 << bits;
            [p - 1, p, p + 1, -p + 1, -p, -p - 1]
        })
        .collect();
    for &a in &edges {
        assert_eq!(i128::try_from(&-Integer::from(a)), Ok(-a), "-{a}");
        for &b in &edges {
            let (x, y) = (Integer::from(a), Integer::from(b));
            assert_eq!(i128::try_from(&(&x + &y)), Ok(a + b), "{a} + {b}");
            assert_eq!(i128::try_from(&(&x - &y)), Ok(a - b), "{a} - {b}");
        }
    }
}

#[test]
fn sums_of_big_numbers() {
    let mut seed = 99;
    for n in [1, 7, 8, 9, 15, 16, 17, 100, 1001] {
        for m in [1, 8, 9, 64, 333] {
            let (a, b) = (random(&mut seed, n), -&random(&mut seed, m));
            assert_eq!(&(&a + &b) - &b, a, "{n} + {m}");
            assert_eq!(&(&a - &b) + &b, a, "{n} - {m}");
            assert_eq!(&a - &a, int("0"));
            assert_eq!(-&(-&b), b);
            assert_eq!(&b + &(-&b), int("0"));
        }
    }
}
