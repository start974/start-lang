//! The look of `kir` (`--debug resolution`, `--debug inference`).

use super::Style;
use ir::kir::printer::Ann;
use std::fmt;

/// the width of `kir` printed and the look of each piece;
/// `Theme::default()` has no color
#[derive(Debug, Clone)]
pub struct Theme {
    width: usize,
    keyword: Style,
    operator: Style,
    def_var: Style,
    expr_var: Style,
    ty_var: Style,
    builtin_type: Style,
    number: Style,
    character: Style,
    boolean: Style,
    documentation: Style,
    comment: Style,
    error: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            width: 80,
            keyword: Style::default(),
            operator: Style::default(),
            def_var: Style::default(),
            expr_var: Style::default(),
            ty_var: Style::default(),
            builtin_type: Style::default(),
            number: Style::default(),
            character: Style::default(),
            boolean: Style::default(),
            documentation: Style::default(),
            comment: Style::default(),
            error: Style::default(),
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
            ty_var: Style::rgb(0x66, 0xd9, 0xef).italic(),
            builtin_type: Style::rgb(0x66, 0xd9, 0xef),
            number: Style::rgb(0xae, 0x81, 0xff),
            character: Style::rgb(0xe6, 0xdb, 0x74),
            boolean: Style::rgb(0xae, 0x81, 0xff),
            documentation: Style::rgb(0xfd, 0x97, 0x1f).italic(),
            comment: Style::rgb(0x75, 0x71, 0x5e).italic(),
            error: Style::rgb(0xf9, 0x26, 0x72).bold(),
        }
    }
}

impl ir::kir::printer::Theme<Ann> for Theme {
    fn width(&self) -> usize {
        self.width
    }

    fn write(&self, ann: &Ann, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let style = match ann {
            Ann::Keyword => self.keyword,
            Ann::Operator => self.operator,
            Ann::DefVar => self.def_var,
            Ann::ExprVar => self.expr_var,
            Ann::TyVar => self.ty_var,
            Ann::BuiltinType => self.builtin_type,
            Ann::Number => self.number,
            Ann::Character => self.character,
            Ann::Boolean => self.boolean,
            Ann::Documentation => self.documentation,
            Ann::Comment => self.comment,
            Ann::Error => self.error,
        };
        write!(out, "{}", style.paint(text))
    }
}
