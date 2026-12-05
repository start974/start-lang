//! The numbers and the decimal numbers: their base, their digits, their suffix.

use super::digit::{digit, digit_bin, digit_hex, digit_oct};
use super::{Emitter, Lex, report};
use crate::lexing::base::Base;
use crate::lexing::error::Custom;
use bigdecimal::BigDecimal;
use chumsky::prelude::*;
use ir::builtin::{Float, Integer};
use ir::token::{Decimal, Number};
use num_bigint::BigUint;
use std::str::FromStr as _;

// ============================================================================
// Number
// ============================================================================
/// lex the letters, digits and `_` that follow a number: its error if there
/// are any (`42x`), so that a number is never split in two tokens
fn word<'src>() -> impl Lex<'src, &'src str> {
    any()
        .filter(|c: &char| c.is_ascii_alphanumeric() || *c == '_')
        .repeated()
        .to_slice()
}

/// the error `Custom::InvalidDigit(base)` on the first character of `rest`,
/// what follows a number that ends at `end`; whether there was one
fn invalid_digit<'src>(rest: &str, end: usize, base: Base, emitter: &mut Emitter<'src>) -> bool {
    let Some(c) = rest.chars().next() else {
        return false;
    };
    let start = end - rest.len();
    report(
        emitter,
        (start..start + c.len_utf8()).into(),
        Custom::InvalidDigit(base),
    );
    true
}

/// lex digits `D` separated by `_`, read whole: a `_` is part of it only
/// between two digits
/// ```ebnf
/// NUMBER_F(D) := D ("_"* D)*
/// ```
fn number_f<'src, D>(digit: impl Fn() -> D) -> impl Lex<'src, &'src str>
where
    D: Lex<'src, char>,
{
    digit()
        .then(just('_').repeated().then(digit()).repeated())
        .to_slice()
}

/// lex the type written after a number
/// ```ebnf
/// NUMBER_SUFFIX :=
///   "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
/// | "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
/// ```
fn number_suffix<'src>() -> impl Lex<'src, Integer> {
    // `just` of each name; no name starts another one
    choice(Integer::ALL.map(|ty| just(ty.source_name()).to(ty))).labelled("NUMBER_SUFFIX")
}

/// lex a number of `base`: `prefix`, its digits, its suffix; then all the
/// letters, digits and `_` that follow, so that a number is never split in two
/// tokens, are the error `Custom::InvalidDigit` on the first of them, the
/// number read up to it. No digit after the prefix is `Custom::WithoutDigit`,
/// the number read as 0
fn number_in<'src, D>(
    prefix: impl Lex<'src, ()>,
    digit: impl Fn() -> D,
    base: Base,
) -> impl Lex<'src, Number>
where
    D: Lex<'src, char>,
{
    prefix
        .ignore_then(number_f(digit).or_not())
        .then(number_suffix().or_not())
        .then(word())
        .validate(move |((digits, suffix), rest), e, emitter| {
            let span: SimpleSpan = e.span();
            if !invalid_digit(rest, span.end, base, emitter) && digits.is_none() {
                report(emitter, span, Custom::WithoutDigit(base));
            }
            let digits: String = digits.unwrap_or_default().replace('_', "");
            Number {
                // `lowering` checks that the value fits the type of its suffix
                value: BigUint::parse_bytes(digits.as_bytes(), base.radix()).unwrap_or_default(),
                suffix,
                text: e.slice().to_string(),
            }
        })
}

/// lex number: decimal, or hexadecimal, octal or binary after its prefix, then
/// its suffix if it has one
/// ```ebnf
/// NUMBER :=
///   NUMBER_F(DIGIT)
/// | "0" ("x" | "X") NUMBER_F(DIGIT_HEX)
/// | "0" ("o" | "O") NUMBER_F(DIGIT_OCT)
/// | "0" ("b" | "B") NUMBER_F(DIGIT_BIT)
/// ```
pub fn number<'src>() -> impl Lex<'src, Number> {
    let prefix = |c: &'static str| just('0').then(one_of(c)).ignored();
    choice((
        number_in(prefix("xX"), digit_hex, Base::Hex).labelled("NUMBER_HEX"),
        number_in(prefix("oO"), digit_oct, Base::Oct).labelled("NUMBER_OCT"),
        number_in(prefix("bB"), digit_bin, Base::Bin).labelled("NUMBER_BIT"),
        number_in(digit().rewind().ignored(), digit, Base::Dec).labelled("NUMBER_DEC"),
    ))
    .labelled("NUMBER")
}

/// lex the exponent of a decimal number, its sign included; an `e` without
/// digit is no exponent, the decimal reports it
/// ```ebnf
/// EXPONENT := ("e" | "E") "-"? NUMBER_F(DIGIT)
/// ```
fn exponent<'src>() -> impl Lex<'src, ()> {
    one_of("eE")
        .then(just('-').or_not())
        .then(number_f(digit))
        .ignored()
        .labelled("EXPONENT")
}

/// lex the type written after a decimal number
/// ```ebnf
/// FLOAT_SUFFIX := "f32" | "f64"
/// ```
fn float_suffix<'src>() -> impl Lex<'src, Float> {
    choice((just("f32").to(Float::F32), just("f64").to(Float::F64))).labelled("FLOAT_SUFFIX")
}

/// lex a decimal number: digits and a point, digits after it or none (`1.`),
/// an exponent, a suffix; its value is exact, rounded once its type is known.
/// A character that is no digit (an `e` without digit included) is the error
/// `Custom::InvalidDigit`, the token kept; an exponent that does not fit 64
/// bits is `Custom::ExponentTooLarge`, the number read as 0
/// ```ebnf
/// DECIMAL := NUMBER_F(DIGIT) "." NUMBER_F(DIGIT)? EXPONENT? FLOAT_SUFFIX?
/// ```
pub fn decimal<'src>() -> impl Lex<'src, Decimal> {
    number_f(digit)
        .then(just('.'))
        .then(number_f(digit).or_not())
        .then(exponent().or_not())
        .to_slice()
        .then(float_suffix().or_not())
        .then(word())
        .validate(|((body, suffix), rest): ((&str, _), &str), e, emitter| {
            invalid_digit(rest, e.span().end, Base::Dec, emitter);
            let value = BigDecimal::from_str(&body.replace('_', "")).unwrap_or_else(|_| {
                report(emitter, e.span(), Custom::ExponentTooLarge);
                BigDecimal::default()
            });
            Decimal {
                value,
                suffix,
                text: e.slice().to_string(),
            }
        })
        .labelled("DECIMAL")
}
