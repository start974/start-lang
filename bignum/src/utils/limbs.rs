//! The operations on unsigned limbs, little-endian `u64` slices, shared by
//! `BInt` and `BUint`.

/// below this size (in limbs) the schoolbook is faster than the recursion
const KARATSUBA_THRESHOLD: usize = 32;

/// `a * b`, unsigned little-endian limbs, in `a.len() + b.len()` limbs:
/// with `a = a0 + a1·B^m` and `b = b0 + b1·B^m`, three products instead of
/// four: `a0·b0`, `a1·b1` and `(a0 + a1)(b0 + b1)`, whose difference with
/// the first two is `a0·b1 + a1·b0`
pub(crate) fn karatsuba(a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.len().min(b.len()) < KARATSUBA_THRESHOLD {
        return schoolbook(a, b);
    }
    let m = a.len().max(b.len()).div_ceil(2);
    let (a0, a1) = a.split_at(m.min(a.len()));
    let (b0, b1) = b.split_at(m.min(b.len()));
    let z0 = karatsuba(a0, b0);
    let z2 = karatsuba(a1, b1);
    let mut z1 = karatsuba(&sum(a0, a1), &sum(b0, b1));
    sub_from(&mut z1, &z0);
    sub_from(&mut z1, &z2);
    let mut product = vec![0; a.len() + b.len()];
    add_to(&mut product, &z0);
    add_to(&mut product[m..], &z1);
    add_to(&mut product[2 * m..], &z2);
    product
}

pub(crate) fn schoolbook(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut product = vec![0u64; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u128;
        for (j, &y) in b.iter().enumerate() {
            // at most `2^128 - 1`: no overflow
            let v = u128::from(product[i + j]) + u128::from(x) * u128::from(y) + carry;
            product[i + j] = v as u64;
            carry = v >> 64;
        }
        product[i + b.len()] = carry as u64;
    }
    product
}

pub(crate) fn sum(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut sum = vec![0; a.len().max(b.len()) + 1];
    add_to(&mut sum, a);
    add_to(&mut sum, b);
    sum
}

/// `acc += x`, the result fits in `acc`
pub(crate) fn add_to(acc: &mut [u64], x: &[u64]) {
    let (x, mut carry) = (trim(x), false);
    for (i, limb) in acc.iter_mut().enumerate() {
        let x = x.get(i).copied();
        if x.is_none() && !carry {
            break;
        }
        let (sum, c1) = limb.overflowing_add(x.unwrap_or(0));
        let (sum, c2) = sum.overflowing_add(u64::from(carry));
        (*limb, carry) = (sum, c1 || c2);
    }
}

/// `acc -= x`, `acc` is at least `x`
pub(crate) fn sub_from(acc: &mut [u64], x: &[u64]) {
    let (x, mut borrow) = (trim(x), false);
    for (i, limb) in acc.iter_mut().enumerate() {
        let x = x.get(i).copied();
        if x.is_none() && !borrow {
            break;
        }
        let (diff, b1) = limb.overflowing_sub(x.unwrap_or(0));
        let (diff, b2) = diff.overflowing_sub(u64::from(borrow));
        (*limb, borrow) = (diff, b1 || b2);
    }
}

/// `a / b` and `a % b`, unsigned little-endian limbs without trailing zero
/// limb, `b` not zero
pub(crate) fn div_rem_limbs(a: &[u64], b: &[u64]) -> (Vec<u64>, Vec<u64>) {
    if a.len() < b.len() {
        return (Vec::new(), a.to_vec());
    }
    if let [d] = b {
        let mut quotient = a.to_vec();
        let remainder = divide_small(&mut quotient, *d);
        return (trim(&quotient).to_vec(), trim(&[remainder]).to_vec());
    }
    // the divisor is shifted to have its high bit set: the estimate of a
    // limb of the quotient is then at most 2 too large
    let shift = b[b.len() - 1].leading_zeros();
    let b = shifted_left(b, shift, 0);
    let mut a = shifted_left(a, shift, 1);
    let n = b.len();
    let mut quotient = vec![0u64; a.len() - n];
    for j in (0..quotient.len()).rev() {
        let top = (u128::from(a[j + n]) << 64) | u128::from(a[j + n - 1]);
        let (mut estimate, mut rest) = (top / u128::from(b[n - 1]), top % u128::from(b[n - 1]));
        while estimate > u128::from(u64::MAX)
            || estimate * u128::from(b[n - 2]) > (rest << 64 | u128::from(a[j + n - 2]))
        {
            estimate -= 1;
            rest += u128::from(b[n - 1]);
            if rest > u128::from(u64::MAX) {
                break;
            }
        }
        quotient[j] = subtract_multiple(&mut a[j..=j + n], &b, estimate as u64);
    }
    a.truncate(n);
    let remainder = shifted_right(&a, shift);
    (trim(&quotient).to_vec(), trim(&remainder).to_vec())
}

/// `limbs / d` in place, and the remainder
pub(crate) fn divide_small(limbs: &mut [u64], d: u64) -> u64 {
    let mut remainder = 0u128;
    for limb in limbs.iter_mut().rev() {
        let current = (remainder << 64) | u128::from(*limb);
        *limb = (current / u128::from(d)) as u64;
        remainder = current % u128::from(d);
    }
    remainder as u64
}

/// `limbs * 2^shift` (`shift` below 64) in `len(limbs) + extra` limbs
pub(crate) fn shifted_left(limbs: &[u64], shift: u32, extra: usize) -> Vec<u64> {
    let mut out = vec![0; limbs.len() + extra];
    for (i, &limb) in limbs.iter().enumerate() {
        out[i] |= limb << shift;
        if shift > 0 && limb >> (64 - shift) != 0 {
            out[i + 1] |= limb >> (64 - shift);
        }
    }
    out
}

/// `limbs / 2^shift` (`shift` below 64) rounded down
pub(crate) fn shifted_right(limbs: &[u64], shift: u32) -> Vec<u64> {
    (0..limbs.len())
        .map(|i| {
            let high = limbs.get(i + 1).copied().unwrap_or(0);
            (limbs[i] >> shift)
                | high
                    .checked_shl(64 - shift)
                    .filter(|_| shift > 0)
                    .unwrap_or(0)
        })
        .collect()
}

/// `window -= estimate * b` where the window has one more limb than `b`;
/// if it was too large by one, `b` is added back: the digit of the quotient
pub(crate) fn subtract_multiple(window: &mut [u64], b: &[u64], mut estimate: u64) -> u64 {
    let (mut carry, mut borrow) = (0u64, false);
    for (limb, &b) in window.iter_mut().zip(b) {
        let product = u128::from(estimate) * u128::from(b) + u128::from(carry);
        carry = (product >> 64) as u64;
        let (diff, b1) = limb.overflowing_sub(product as u64);
        let (diff, b2) = diff.overflowing_sub(u64::from(borrow));
        (*limb, borrow) = (diff, b1 || b2);
    }
    let top = window.len() - 1;
    let (diff, b1) = window[top].overflowing_sub(carry);
    let (diff, b2) = diff.overflowing_sub(u64::from(borrow));
    window[top] = diff;
    if b1 || b2 {
        estimate -= 1;
        let mut carry = false;
        for (limb, &b) in window.iter_mut().zip(b) {
            let (sum, c1) = limb.overflowing_add(b);
            let (sum, c2) = sum.overflowing_add(u64::from(carry));
            (*limb, carry) = (sum, c1 || c2);
        }
        window[top] = window[top].wrapping_add(u64::from(carry));
    }
    estimate
}

/// `limbs` without its trailing zero limbs
pub(crate) fn trim(limbs: &[u64]) -> &[u64] {
    &limbs[..limbs.iter().rposition(|&l| l != 0).map_or(0, |i| i + 1)]
}

/// `op` on each limb of the two numbers, the shorter one extended by zeros
pub(crate) fn bitwise_limbs<F>(a: &[u64], b: &[u64], op: F) -> Vec<u64>
where
    F: Fn(u64, u64) -> u64,
{
    let limb = |x: &[u64], i| x.get(i).copied().unwrap_or(0);
    (0..a.len().max(b.len()))
        .map(|i| op(limb(a, i), limb(b, i)))
        .collect()
}

/// `limbs * factor + add` in place, `limbs` little-endian
pub(crate) fn mul_add(limbs: &mut Vec<u64>, factor: u64, add: u64) {
    let mut carry = u128::from(add);
    for limb in limbs.iter_mut() {
        let value = u128::from(*limb) * u128::from(factor) + carry;
        (*limb, carry) = (value as u64, value >> 64);
    }
    if carry > 0 {
        limbs.push(carry as u64);
    }
}

/// a number of bits, as a `usize`; panics if it is negative or too large
pub(crate) fn amount<T: TryInto<usize>>(bits: T) -> usize {
    let Ok(bits) = bits.try_into() else {
        panic!("invalid shift amount");
    };
    bits
}
