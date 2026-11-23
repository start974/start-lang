use std::fmt;

use crate::Integer;
use crate::div::divide_small;

/// 10^19, the largest power of ten in a `u64`
const CHUNK: u64 = 10_000_000_000_000_000_000;

impl Integer {
    /// its absolute value in base 10: 19 digits at a time, by dividing its
    /// limbs by 10^19
    fn decimal(&self) -> String {
        let mut limbs = self.limbs();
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
}

impl fmt::Display for Integer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(!self.is_negative(), "", &self.decimal())
    }
}
