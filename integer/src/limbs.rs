use crate::Integer;

/// The multiplication, the division and the display work on limbs: the
/// absolute value as little-endian `u64`, which takes eight times fewer steps
/// than the bytes, and `u128` for the intermediate results.
impl Integer {
    /// its absolute value in `u64` limbs, without trailing zero limb (none
    /// for zero)
    pub(crate) fn limbs(&self) -> Vec<u64> {
        let mut limbs = Vec::<u64>::from(self.abs());
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        limbs
    }

    /// the non-negative number of these `u64` limbs
    pub(crate) fn from_limbs(limbs: &[u64]) -> Integer {
        limbs.iter().copied().chain([0]).collect() // a zero limb for the sign
    }
}

/// `limbs` without its trailing zero limbs
pub(crate) fn trim(limbs: &[u64]) -> &[u64] {
    &limbs[..limbs.iter().rposition(|&l| l != 0).map_or(0, |i| i + 1)]
}
