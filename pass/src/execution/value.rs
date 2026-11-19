use ir::lir;
use ir::tir::printer::{Ann, Pretty};
use ir::token::printer::character;
use pretty::RcDoc;

// =========================================================================
// Value
// =========================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Nat(lir::Nat),
    Bool(bool),
    Char(char),
}

/// as a constant of `tir`, a number by groups of 3 digits (`1_000`)
impl Pretty for Value {
    type Ann = Ann;

    fn pretty(&self) -> RcDoc<'_, Ann> {
        match self {
            Self::Nat(n) => RcDoc::text(grouped(&n.to_string())).annotate(Ann::Number),
            Self::Bool(b) => RcDoc::text(b.to_string()).annotate(Ann::Boolean),
            Self::Char(c) => RcDoc::text(character(*c)).annotate(Ann::Character),
        }
    }
}

/// `digits` by groups of 3, from the right, separated by `_`
fn grouped(digits: &str) -> String {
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
            lir::Constant::Nat(n) => Self::Nat(n.clone()),
            lir::Constant::Bool(b) => Self::Bool(*b),
            lir::Constant::Char(c) => Self::Char(*c),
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
        assert_eq!(shown(Value::Nat(1234567u32.into())), "1_234_567");
        assert_eq!(shown(Value::Nat(123u32.into())), "123");
        assert_eq!(shown(Value::Bool(true)), "true");
        assert_eq!(shown(Value::Char('\n')), "'\\n'");
    }
}
