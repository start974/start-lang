//! The look of `lir` (`--debug codegen`).

use super::Style;
use ir::lir::printer::Ann;
use std::fmt;

/// the width of `lir` printed and the look of each piece;
/// `Theme::default()` has no color
#[derive(Debug, Clone)]
pub struct Theme {
    width: usize,
    keyword: Style,
    operator: Style,
    def_var: Style,
    expr_var: Style,
    number: Style,
    character: Style,
    boolean: Style,
    comment: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            width: 80,
            keyword: Style::default(),
            operator: Style::default(),
            def_var: Style::default(),
            expr_var: Style::default(),
            number: Style::default(),
            character: Style::default(),
            boolean: Style::default(),
            comment: Style::default(),
        }
    }
}

impl Theme {
    /// with colors, for a terminal: molokai-like, as the tokens
    pub fn colored() -> Self {
        Self {
            width: 80,
            keyword: Style::rgb(0xf9, 0x26, 0x72),
            operator: Style::rgb(0xf9, 0x26, 0x72),
            def_var: Style::rgb(0xa6, 0xe2, 0x2e),
            expr_var: Style::rgb(0xf8, 0xf8, 0xf2),
            number: Style::rgb(0xae, 0x81, 0xff),
            character: Style::rgb(0xe6, 0xdb, 0x74),
            boolean: Style::rgb(0xae, 0x81, 0xff),
            comment: Style::rgb(0x75, 0x71, 0x5e).italic(),
        }
    }
}

impl ir::lir::printer::Theme<Ann> for Theme {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let style = match ann {
            Ann::Keyword => self.keyword,
            Ann::Operator => self.operator,
            Ann::DefVar => self.def_var,
            Ann::ExprVar => self.expr_var,
            Ann::Number => self.number,
            Ann::Character => self.character,
            Ann::Boolean => self.boolean,
            Ann::Comment => self.comment,
        };
        write!(out, "{}", style.paint(text))
    }
}
