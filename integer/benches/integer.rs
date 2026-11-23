//! `cargo bench -p integer` runs every case, `cargo bench -p integer -- mul`
//! the ones with `mul` in their name. No dependency: each case is run in
//! batches of about 20 ms, and the median batch gives the time of one call.

use std::hint::black_box;
use std::time::{Duration, Instant};

use integer::Integer;

/// a number of `digits` decimal digits, none zero, that depends on `seed`
fn number(digits: usize, seed: usize) -> Integer {
    let text: String = (0..digits)
        .map(|i| char::from(b'1' + ((i * 7 + seed) % 9) as u8))
        .collect();
    text.parse().unwrap()
}

/// the time of one call of `f`: the median of 9 batches
fn measure<T>(mut f: impl FnMut() -> T) -> Duration {
    let start = Instant::now();
    black_box(f());
    let once = start.elapsed().max(Duration::from_nanos(1));
    let calls = (Duration::from_millis(20).as_nanos() / once.as_nanos()).clamp(1, 100_000) as u32;
    let mut batches: Vec<Duration> = (0..9)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..calls {
                black_box(f());
            }
            start.elapsed() / calls
        })
        .collect();
    batches.sort();
    batches[batches.len() / 2]
}

fn main() {
    let filter = std::env::args().skip(1).find(|arg| !arg.starts_with('-'));
    let run = |name: String, f: &mut dyn FnMut() -> usize| {
        if filter.as_ref().is_none_or(|filter| name.contains(filter)) {
            println!("{name:<28} {:>12.2?}", measure(f));
        }
    };
    for digits in [100, 1_000, 10_000, 100_000] {
        let (a, b, half) = (number(digits, 1), number(digits, 5), number(digits, 3));
        let product = &a * &b;
        run(format!("add {digits}"), &mut || (&a + &b).size());
        run(format!("mul {digits}"), &mut || (&a * &b).size());
        run(format!("div {}/{digits}", 2 * digits), &mut || {
            product.div_rem(&half).0.size()
        });
        run(format!("display {}", 2 * digits), &mut || {
            product.to_string().len()
        });
        run(format!("shift {digits}"), &mut || (&a << 12345usize).size());
        if digits <= 10_000 {
            let text = a.to_string();
            run(format!("parse {digits}"), &mut || {
                text.parse::<Integer>().unwrap().size()
            });
        }
    }
    let (base, exp) = (Integer::from(3u8), Integer::from(10_000u32));
    run("pow 3^10000".into(), &mut || base.pow(&exp).size());
    let (a, b) = (number(2_000, 1), number(1_500, 5));
    run("gcd 2000/1500".into(), &mut || a.gcd(&b).size());
}
