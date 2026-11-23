use std::fmt;

use crate::Integer;
use crate::div::divide_small;

/// 10^19, the largest power of ten in a `u64`
const CHUNK: u64 = 10_000_000_000_000_000_000;

/// the number of digits of `CHUNK`, minus one
const CHUNK_DIGITS: usize = 19;

/// below this size (in bytes) a number is written by dividing its limbs by
/// 10^19, which takes a pass over them for each 19 digits: quadratic, but
/// faster than the recursion on small numbers
const SPLIT_THRESHOLD: usize = 256;

impl Integer {
    /// its absolute value in base 10: split in two by the power of ten
    /// `10^(19·2^k)` of half its length, each half again, down to numbers
    /// small enough to be written directly. The powers are squared from
    /// `10^19`, so each division is between numbers of similar sizes.
    fn decimal(&self) -> String {
        let number = self.abs();
        if number.size() <= SPLIT_THRESHOLD {
            return small_decimal(&number);
        }
        let mut powers = vec![Integer::from(CHUNK)];
        while powers.last().is_some_and(|power| *power <= number) {
            let power = powers.last().expect("one power");
            powers.push(power * power);
        }
        let mut digits = String::new();
        write_digits(&number, powers.len() - 1, &powers, false, &mut digits);
        digits
    }
}

/// `number`, below `powers[level]` (`10^(19·2^level)`), written in `out`:
/// padded with zeros to its `19·2^level` digits if `pad`, as a part that is
/// not the first
fn write_digits(number: &Integer, level: usize, powers: &[Integer], pad: bool, out: &mut String) {
    if level == 0 || number.size() <= SPLIT_THRESHOLD {
        let digits = small_decimal(number);
        if pad {
            let width = CHUNK_DIGITS << level;
            out.extend(std::iter::repeat_n('0', width.saturating_sub(digits.len())));
        }
        out.push_str(&digits);
        return;
    }
    let (high, low) = number.div_rem(&powers[level - 1]);
    // a zero high part is nothing at the start, zeros inside
    let low_pad = pad || !high.is_zero();
    if low_pad {
        write_digits(&high, level - 1, powers, pad, out);
    }
    write_digits(&low, level - 1, powers, low_pad, out);
}

/// a number in base 10, 19 digits at a time, by dividing its limbs by 10^19
fn small_decimal(number: &Integer) -> String {
    let mut limbs = number.abs_limbs();
    let mut chunks = Vec::new();
    while !limbs.is_empty() {
        chunks.push(divide_small(&mut limbs, CHUNK));
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
    }
    let mut chunks = chunks.into_iter().rev();
    let mut digits = chunks.next().unwrap_or(0).to_string();
    for c in chunks {
        digits.push_str(&format!("{c:019}"));
    }
    digits
}

impl fmt::Display for Integer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(!self.is_negative(), "", &self.decimal())
    }
}
