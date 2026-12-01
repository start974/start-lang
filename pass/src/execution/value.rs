use ir::lir;
use ir::tir::printer::{Ann, Pretty};
use ir::token::printer::character;
use pretty::RcDoc;

// =========================================================================
// Value
// =========================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(Box<i128>),
    Isize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(Box<u128>),
    Usize(usize),
    Bool(bool),
    Char(char),
}

/// as a constant of `tir`, a number by groups of 3 digits (`1_000`)
impl Pretty for Value {
    type Ann = Ann;

    fn pretty(&self) -> RcDoc<'_, Ann> {
        match self {
            Self::I8(n) => number(n),
            Self::I16(n) => number(n),
            Self::I32(n) => number(n),
            Self::I64(n) => number(n),
            Self::I128(n) => number(n),
            Self::Isize(n) => number(n),
            Self::U8(n) => number(n),
            Self::U16(n) => number(n),
            Self::U32(n) => number(n),
            Self::U64(n) => number(n),
            Self::U128(n) => number(n),
            Self::Usize(n) => number(n),
            Self::Bool(b) => RcDoc::text(b.to_string()).annotate(Ann::Boolean),
            Self::Char(c) => RcDoc::text(character(*c)).annotate(Ann::Character),
        }
    }
}

/// the integer `n`, by groups of 3 digits
fn number<'a>(n: &impl ToString) -> RcDoc<'a, Ann> {
    RcDoc::text(grouped(&n.to_string())).annotate(Ann::Number)
}

/// `digits` by groups of 3, from the right, separated by `_`; a minus sign stays
/// in front
fn grouped(digits: &str) -> String {
    if let Some(rest) = digits.strip_prefix('-') {
        return format!("-{}", grouped(rest));
    }
    let mut res = String::new();
    for (i, c) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            res.push('_');
        }
        res.push(c);
    }
    res.chars().rev().collect()
}

impl From<&lir::Constant> for Value {
    fn from(c: &lir::Constant) -> Self {
        match c {
            lir::Constant::I8(n) => Self::I8(*n),
            lir::Constant::I16(n) => Self::I16(*n),
            lir::Constant::I32(n) => Self::I32(*n),
            lir::Constant::I64(n) => Self::I64(*n),
            lir::Constant::I128(n) => Self::I128(n.clone()),
            lir::Constant::Isize(n) => Self::Isize(*n),
            lir::Constant::U8(n) => Self::U8(*n),
            lir::Constant::U16(n) => Self::U16(*n),
            lir::Constant::U32(n) => Self::U32(*n),
            lir::Constant::U64(n) => Self::U64(*n),
            lir::Constant::U128(n) => Self::U128(n.clone()),
            lir::Constant::Usize(n) => Self::Usize(*n),
            lir::Constant::F32(_) | lir::Constant::F64(_) => {
                todo!("vm: a floating-point number")
            }
            lir::Constant::Bool(b) => Self::Bool(*b),
            lir::Constant::Character(c) => Self::Char(*c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ir::tir::printer::{Plain, Printer as _};

    #[test]
    fn printed_as_constants() {
        let shown = |v: Value| Plain.string_of(&v);
        assert_eq!(shown(Value::U32(1234567)), "1_234_567");
        assert_eq!(shown(Value::U8(123)), "123");
        assert_eq!(shown(Value::I8(-123)), "-123");
        assert_eq!(shown(Value::I64(-1234567)), "-1_234_567");
        assert_eq!(shown(Value::Bool(true)), "true");
        assert_eq!(shown(Value::Char('\n')), "'\\n'");
    }
}
