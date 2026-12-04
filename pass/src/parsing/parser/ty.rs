use super::{Parse, Tokens, operator, variable};
use chumsky::prelude::*;
use ir::pir;
use ir::token::{Keyword, Symbol, Token, TokenKind};

// ===========================================================================
// Type
// ===========================================================================

/// parse type variable
/// ```ebnf
/// type_variable := IDENTIFIER
/// ```
pub fn ty_var<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::TypeName>>
where
    I: Tokens<'tokens>,
{
    variable()
        .map(|var| var.map(pir::TypeName))
        .labelled("type_variable")
}

/// parse type builtin
/// ```ebnf
/// type_builtin :=
///   "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
/// | "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
/// | "f32" | "f64"
/// | "bool" | "char"
/// ```
pub fn ty_builtin<'tokens, I>() -> impl Parse<'tokens, I, Token<pir::ty::BuiltinType>>
where
    I: Tokens<'tokens>,
{
    any()
        .filter(|token: &&Token<TokenKind>| builtin(token).is_some())
        .map(|token| token.with_value(builtin(token).expect("kept by the filter")))
        .labelled("type_builtin")
}

/// the builtin type a token names, if it is its keyword
fn builtin(token: &Token<TokenKind>) -> Option<pir::ty::BuiltinType> {
    use pir::ty::{BuiltinType, Float, Signed, Unsigned};
    let TokenKind::Keyword(keyword) = token.value else {
        return None;
    };
    Some(match keyword {
        Keyword::I8 => Signed::I8.into(),
        Keyword::I16 => Signed::I16.into(),
        Keyword::I32 => Signed::I32.into(),
        Keyword::I64 => Signed::I64.into(),
        Keyword::I128 => Signed::I128.into(),
        Keyword::Isize => Signed::Isize.into(),
        Keyword::U8 => Unsigned::U8.into(),
        Keyword::U16 => Unsigned::U16.into(),
        Keyword::U32 => Unsigned::U32.into(),
        Keyword::U64 => Unsigned::U64.into(),
        Keyword::U128 => Unsigned::U128.into(),
        Keyword::Usize => Unsigned::Usize.into(),
        Keyword::F32 => Float::F32.into(),
        Keyword::F64 => Float::F64.into(),
        Keyword::Bool => BuiltinType::Bool,
        Keyword::Char => BuiltinType::Char,
        Keyword::Def | Keyword::Type | Keyword::Main | Keyword::True | Keyword::False => {
            return None;
        }
    })
}

/// parse type
/// ```ebnf
/// type := type_builtin | type_variable
/// ```
pub fn ty<'tokens, I>() -> impl Parse<'tokens, I, pir::Type>
where
    I: Tokens<'tokens>,
{
    let builtin = ty_builtin().map(pir::Type::Builtin);
    let var = ty_var().map(pir::Type::Variable);

    choice((builtin, var)).labelled("type")
}

/// parse type definition
/// ```ebnf
/// type_definition := type_variable ":=" type
/// ```
pub fn type_definition<'tokens, I>() -> impl Parse<'tokens, I, pir::definition::Type>
where
    I: Tokens<'tokens>,
{
    let eq_def = operator(Symbol::EqDef, pir::definition::EqDef).labelled("\":=\"");
    ty_var()
        .then(eq_def)
        .then(ty())
        .map(|((name, eq_def), ty)| pir::definition::Type { name, eq_def, ty })
}
