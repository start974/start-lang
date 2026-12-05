//! The text of a node, in the look of the theme of its IR, as a string or on
//! stdout.

use super::{Look, Printer, Themed};
use ir::token::printer::Pretty as IrPretty;
use ir::token::printer::Printer as _;
use ir::{kir, lir, pir, sir, tir, token};

// ============================================================================
// Any IR
// ============================================================================

impl Printer {
    /// the text of `x`, in the look of the theme of its IR
    pub fn string_of<'p, A, P>(&'p self, x: &P) -> String
    where
        A: Themed,
        P: IrPretty<Look<'p, A>>,
    {
        Look::new(self).string_of(x)
    }
}

// ============================================================================
// Each IR
// ============================================================================

/// `string_of_$ir` and `println_$ir`, for the nodes of the IR `$ir`
macro_rules! per_ir {
    ($($ir:ident => $string_of:ident, $println:ident);* $(;)?) => {
        impl Printer {$(
            #[doc = concat!("the text of `x`, a node of `", stringify!($ir), "`, in the look of its theme")]
            pub fn $string_of<'p, P>(&'p self, x: &P) -> String
            where
                P: IrPretty<Look<'p, $ir::printer::Ann>>,
            {
                self.string_of::<$ir::printer::Ann, _>(x)
            }

            #[doc = concat!("`x`, a node of `", stringify!($ir), "`, on stdout, then a newline, in the look of its theme")]
            pub fn $println<'p, P>(&'p self, x: &P)
            where
                P: IrPretty<Look<'p, $ir::printer::Ann>>,
            {
                println!("{}", self.$string_of(x));
            }
        )*}
    };
}

per_ir! {
    token => string_of_token, println_token;
    pir => string_of_pir, println_pir;
    sir => string_of_sir, println_sir;
    kir => string_of_kir, println_kir;
    tir => string_of_tir, println_tir;
    lir => string_of_lir, println_lir;
}
