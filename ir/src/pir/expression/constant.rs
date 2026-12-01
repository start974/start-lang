use crate::location::Spanned;
use crate::pir::printer::{Ann, Pretty, number, token};
use crate::printer::DocBuilder;
use crate::token::{Decimal, Number, Token};
use pretty::RcDoc;

// ============================================================================
// Constant
// ============================================================================

#[derive(Debug, Clone, Spanned)]
pub enum Constant {
    /// `true`, `false`
    Bool(Token<bool>),
    /// as written: its value and its text
    Number(Token<Number>),
    /// a number with a point, as written
    Decimal(Token<Decimal>),
    Character(Token<char>),
}

impl From<Token<bool>> for Constant {
    fn from(value: Token<bool>) -> Self {
        Constant::Bool(value)
    }
}

impl From<Token<Number>> for Constant {
    fn from(value: Token<Number>) -> Self {
        Constant::Number(value)
    }
}

impl From<Token<Decimal>> for Constant {
    fn from(value: Token<Decimal>) -> Self {
        Constant::Decimal(value)
    }
}

impl From<Token<char>> for Constant {
    fn from(value: Token<char>) -> Self {
        Constant::Character(value)
    }
}

// ============================================================================
// Printing
// ============================================================================

impl<Builder> Pretty<Builder> for Constant
where
    Builder: DocBuilder<Annot = Ann>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Ann> {
        match self {
            Constant::Number(n) => token(n, number(n.value.text.as_str()), true),
            Constant::Decimal(d) => token(d, number(d.value.text.as_str()), true),
            Constant::Character(c) => token(c, c.value.pretty(b).annotate(Ann::Character), true),
            Constant::Bool(v) => token(v, v.value.pretty(b).annotate(Ann::Boolean), true),
        }
    }
}
