//! `cargo bench -p integer` runs every case, `cargo bench -p integer -- mul`
//! the ones with `mul` in their name; the reports (and the comparison with the
//! previous run) are in `target/criterion`.
//!
//! Every operator and function of the crate has a case: the arithmetic, the
//! bits, the comparisons, the operators with a primitive type or an
//! assignment (the same code as the plain one, plus a clone), the conversions
//! and the text.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use bignum::Integer;

/// the numbers of digits of the operands
const SIZES: [usize; 4] = [100, 1_000, 10_000, 100_000];

/// the sizes for the cases that are only a wrapper or linear
const FEW: [usize; 2] = [100, 10_000];

/// the operands of the cases, for a number of decimal digits
struct Operands {
    a: Integer,
    b: Integer,
    /// a copy of `a`, to compare equal numbers
    same: Integer,
    /// `a * b`, twice as long
    product: Integer,
    /// `a` negated
    negative: Integer,
    /// a number of a few bits, for the operators with a number
    small: Integer,
    /// `a` as text, in base 10, 16 and 2
    text: String,
    hex: String,
    binary: String,
    /// `a` as limbs and as bytes
    limbs: Vec<u64>,
    bytes: Vec<i8>,
}

/// a number of `digits` decimal digits, none zero, that depends on `seed`
fn number(digits: usize, seed: usize) -> Integer {
    let text: String = (0..digits)
        .map(|i| char::from(b'1' + ((i * 7 + seed) % 9) as u8))
        .collect();
    text.parse().unwrap()
}

impl Operands {
    fn new(digits: usize) -> Operands {
        let (a, b) = (number(digits, 1), number(digits, 5));
        let limbs: Vec<u64> = a.limbs().collect();
        Operands {
            same: a.clone(),
            product: &a * &b,
            negative: -&a,
            small: Integer::from(12345u32),
            text: a.to_string(),
            hex: limbs.iter().rev().map(|l| format!("{l:016x}")).collect(),
            binary: limbs.iter().rev().map(|l| format!("{l:064b}")).collect(),
            bytes: a.limbs().collect(),
            limbs,
            a,
            b,
        }
    }
}

/// the case `name`, `op` on the operands of each size
fn bench<F, R>(c: &mut Criterion, name: &str, sizes: &[usize], op: F)
where
    F: Fn(&Operands) -> R,
{
    let mut group = c.benchmark_group(name);
    for &digits in sizes {
        let operands = Operands::new(digits);
        let id = BenchmarkId::from_parameter(digits);
        group.bench_with_input(id, &operands, |bencher, operands| {
            bencher.iter(|| black_box(op(black_box(operands))))
        });
    }
    group.finish();
}

fn arithmetic(c: &mut Criterion) {
    bench(c, "add", &SIZES, |o| &o.a + &o.b);
    bench(c, "sub", &SIZES, |o| &o.a - &o.b);
    bench(c, "mul", &SIZES, |o| &o.a * &o.b);
    // the product divided by one of its factors: twice as long as the divisor
    bench(c, "div", &SIZES, |o| &o.product / &o.b);
    bench(c, "rem", &SIZES, |o| &o.product % &o.b);
    bench(c, "div_rem", &SIZES, |o| o.product.div_rem(&o.b));
    bench(c, "neg", &SIZES, |o| -&o.a);
    bench(c, "abs", &SIZES, |o| o.negative.abs());
    bench(c, "gcd", &SIZES[..3], |o| o.a.gcd(&o.b));
    bench(c, "pow_10", &FEW, |o| o.a.pow(&Integer::from(10u8)));
    bench(c, "pow_100", &FEW[..1], |o| o.a.pow(&Integer::from(100u8)));
    let (base, exp) = (Integer::from(3u8), Integer::from(10_000u32));
    c.bench_function("pow_3_10000", |bencher| {
        bencher.iter(|| black_box(&base).pow(black_box(&exp)))
    });
}

fn bits(c: &mut Criterion) {
    bench(c, "and", &SIZES, |o| &o.a & &o.b);
    bench(c, "or", &SIZES, |o| &o.a | &o.b);
    bench(c, "xor", &SIZES, |o| &o.a ^ &o.b);
    bench(c, "not", &SIZES, |o| !&o.a);
    bench(c, "shl", &SIZES, |o| &o.a << 12345usize);
    bench(c, "shr", &SIZES, |o| &o.a >> 12345usize);
    bench(c, "shl_integer", &FEW, |o| &o.a << &o.small);
    bench(c, "shr_integer", &FEW, |o| &o.a >> &o.small);
}

fn comparison(c: &mut Criterion) {
    bench(c, "cmp_different", &SIZES, |o| o.a < o.b);
    bench(c, "cmp_equal", &SIZES, |o| o.a.cmp(&o.same));
    bench(c, "cmp_negative", &SIZES, |o| o.negative < o.a);
    bench(c, "eq_equal", &SIZES, |o| o.a == o.same);
    bench(c, "eq_different", &SIZES, |o| o.a == o.b);
    bench(c, "cmp_primitive", &FEW, |o| o.a > 5i64);
    bench(c, "eq_primitive", &FEW, |o| o.a == 5u8);
}

fn primitives(c: &mut Criterion) {
    bench(c, "add_u8", &FEW, |o| &o.a + 1u8);
    bench(c, "sub_i32", &FEW, |o| &o.a - 1i32);
    bench(c, "mul_u64", &FEW, |o| &o.a * 3u64);
    bench(c, "div_u32", &FEW, |o| &o.a / 7u32);
    bench(c, "rem_u64", &FEW, |o| &o.a % 7u64);
    bench(c, "and_u8", &FEW, |o| &o.a & 255u8);
    bench(c, "or_i16", &FEW, |o| &o.a | 255i16);
    bench(c, "xor_u128", &FEW, |o| &o.a ^ 255u128);
    bench(c, "shl_u8", &FEW, |o| &o.a << 5u8);
    bench(c, "shr_u16", &FEW, |o| &o.a >> 5u16);
}

/// `a op= b`: the operator, and the clone of `a` it needs
fn assignments(c: &mut Criterion) {
    bench(c, "clone", &FEW, |o| o.a.clone());
    bench(c, "add_assign", &FEW, |o| {
        let mut x = o.a.clone();
        x += &o.b;
        x
    });
    bench(c, "sub_assign", &FEW, |o| {
        let mut x = o.a.clone();
        x -= &o.b;
        x
    });
    bench(c, "mul_assign", &FEW, |o| {
        let mut x = o.a.clone();
        x *= &o.b;
        x
    });
    bench(c, "div_assign", &FEW, |o| {
        let mut x = o.product.clone();
        x /= &o.b;
        x
    });
    bench(c, "rem_assign", &FEW, |o| {
        let mut x = o.product.clone();
        x %= &o.b;
        x
    });
    bench(c, "and_assign", &FEW, |o| {
        let mut x = o.a.clone();
        x &= &o.b;
        x
    });
    bench(c, "or_assign", &FEW, |o| {
        let mut x = o.a.clone();
        x |= &o.b;
        x
    });
    bench(c, "xor_assign", &FEW, |o| {
        let mut x = o.a.clone();
        x ^= &o.b;
        x
    });
    bench(c, "shl_assign", &FEW, |o| {
        let mut x = o.a.clone();
        x <<= 12345usize;
        x
    });
    bench(c, "shr_assign", &FEW, |o| {
        let mut x = o.a.clone();
        x >>= 12345usize;
        x
    });
}

fn conversions(c: &mut Criterion) {
    bench(c, "limbs_u64", &FEW, |o| {
        o.a.limbs::<u64>().collect::<Vec<_>>()
    });
    bench(c, "limbs_u8", &FEW, |o| {
        o.a.limbs::<u8>().collect::<Vec<_>>()
    });
    bench(c, "limbs_i16", &FEW, |o| {
        o.a.limbs::<i16>().collect::<Vec<_>>()
    });
    bench(c, "limbs_sum_u64", &FEW, |o| {
        o.a.limbs::<u64>().fold(0u64, u64::wrapping_add)
    });
    bench(c, "from_iter_u64", &FEW, |o| {
        o.limbs.iter().copied().collect::<Integer>()
    });
    bench(c, "from_vec_i8", &FEW, |o| Integer::from(o.bytes.clone()));
    bench(c, "try_from_u64", &FEW, |o| u64::try_from(&o.small));
    bench(c, "try_from_i128", &FEW, |o| i128::try_from(&o.small));
    bench(c, "try_from_too_large", &FEW, |o| u8::try_from(&o.a));
    bench(c, "from_u64", &FEW[..1], |_| Integer::from(123_456_789u64));
    bench(c, "from_i128", &FEW[..1], |_| {
        Integer::from(-123_456_789i128)
    });
    bench(c, "is_zero", &FEW, |o| o.a.is_zero());
    bench(c, "is_negative", &FEW, |o| o.negative.is_negative());
    bench(c, "size", &FEW, |o| o.a.size() + o.a.as_bytes().len());
}

fn text(c: &mut Criterion) {
    bench(c, "display", &SIZES, |o| o.product.to_string());
    bench(c, "parse", &SIZES, |o| o.text.parse::<Integer>());
    bench(c, "parse_hex", &SIZES, |o| {
        Integer::from_str_radix(&o.hex, 16)
    });
    bench(c, "parse_binary", &FEW, |o| {
        Integer::from_str_radix(&o.binary, 2)
    });
    bench(c, "parse_negative", &FEW, |o| {
        format!("-{}", o.text).parse::<Integer>()
    });
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1))
        .sample_size(10);
    targets = arithmetic, bits, comparison, primitives, assignments, conversions, text
}
criterion_main!(benches);
