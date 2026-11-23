use crate::Integer;

impl Integer {
    /// its bytes sign-extended to `n` bytes (`n` is at least its size)
    pub(crate) fn extended(&self, n: usize) -> Vec<u8> {
        let mut bytes: Vec<u8> = self.bytes.iter().map(|&b| b as u8).collect();
        bytes.resize(n, if self.is_negative() { 0xFF } else { 0 });
        bytes
    }
}

/// the number of these two's complement `bytes`
pub(crate) fn from_unsigned(bytes: Vec<u8>) -> Integer {
    Integer::from(bytes.into_iter().map(|b| b as i8).collect::<Vec<_>>())
}

/// `x` without its trailing zero bytes
pub(crate) fn trimmed(x: &[u8]) -> &[u8] {
    &x[..x.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1)]
}

/// the number with these little-endian two's complement `bytes`, in its
/// shortest form (none is zero)
impl From<Vec<i8>> for Integer {
    fn from(mut bytes: Vec<i8>) -> Integer {
        while let [.., before, last] = bytes[..] {
            if !((last == 0 && before >= 0) || (last as u8 == 0xFFu8 && before < 0)) {
                break;
            }
            bytes.pop();
        }
        if bytes.is_empty() {
            bytes.push(0);
        }
        Integer { bytes }
    }
}
