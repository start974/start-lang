//! Printing of a value, as a constant of `tir` (its annotations): an integer
//! by groups of 3 digits (`1_000`), a floating-point number with a point
//! (`1_000.0`, `1.0e30`).

use crate::token::printer::character;
use crate::value::Value;
use pretty::RcDoc;

pub use crate::tir::printer::{Ann, Doc, Plain, Pretty, Printer};

/// as a constant of `tir`, a number by groups of 3 digits (`1_000`)
impl Pretty for Value {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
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
            Self::F32(n) => decimal(&format!("{n:?}")),
            Self::F64(n) => decimal(&format!("{n:?}")),
            Self::Bool(b) => RcDoc::text(b.to_string()).annotate(Ann::Boolean),
            Self::Char(c) => RcDoc::text(character(*c)).annotate(Ann::Character),
        }
    }
}

/// a floating-point number as written by `{:?}` (`1.5`, `1000.0`, `1e30`), its
/// integer part by groups of 3 digits, with a point always: `1_000.0`, `1.0e30`
fn decimal<'a>(written: &str) -> RcDoc<'a, Ann> {
    let (mantissa, exponent) = written.split_at(written.find('e').unwrap_or(written.len()));
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, "0"));
    let text = format!("{}.{fraction}{exponent}", grouped(integer));
    RcDoc::text(text).annotate(Ann::Number)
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
