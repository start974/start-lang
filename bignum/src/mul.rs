use crate::Integer;
use crate::limb::trim;

binary_operator!(Mul mul *, MulAssign mul_assign, Integer::multiply);

impl Integer {
    /// the product, on the limbs of the absolute values (Karatsuba), then
    /// the sign
    pub(crate) fn multiply(&self, other: &Integer) -> Integer {
        let negative = self.is_negative() != other.is_negative();
        let product = Integer::from_limbs(&karatsuba(&self.abs_limbs(), &other.abs_limbs()));
        if negative { -&product } else { product }
    }
}

/// below this size (in limbs) the schoolbook is faster than the recursion
const KARATSUBA_THRESHOLD: usize = 32;

/// `a * b`, unsigned little-endian limbs, in `a.len() + b.len()` limbs:
/// with `a = a0 + a1·B^m` and `b = b0 + b1·B^m`, three products instead of
/// four: `a0·b0`, `a1·b1` and `(a0 + a1)(b0 + b1)`, whose difference with
/// the first two is `a0·b1 + a1·b0`
fn karatsuba(a: &[u64], b: &[u64]) -> Vec<u64> {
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

fn schoolbook(a: &[u64], b: &[u64]) -> Vec<u64> {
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

fn sum(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut sum = vec![0; a.len().max(b.len()) + 1];
    add_to(&mut sum, a);
    add_to(&mut sum, b);
    sum
}

/// `acc += x`, the result fits in `acc`
fn add_to(acc: &mut [u64], x: &[u64]) {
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
fn sub_from(acc: &mut [u64], x: &[u64]) {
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
