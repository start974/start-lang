//! `DocBuilder`: what a node builds its document with. The printer is the
//! builder, it says how it wants the numbers written; a node writes text,
//! spaces and numbers through it, each annotated for its look only.

use bigdecimal::BigDecimal;
use num_bigint::BigInt;
use pretty::RcDoc;
use std::borrow::Cow;

// ============================================================================
// Builder
// ============================================================================

/// the annotated document of a part of an IR, built piece by piece. The
/// annotations `Annot` are the ones of the IR, for the look of each piece.
/// `Aux` is what the builder carries besides its settings: nothing (`()`) for
/// a builder that carries nothing, the names of the program for the one of
/// `Printer` of a builder with its names (`with_aux`)
pub trait DocBuilder<Aux = ()> {
    /// the annotations of the IR: small tags, copied by the printer while it
    /// writes them, for the look of each piece only
    type Annot: Copy + 'static;

    /// what the builder carries
    fn aux(&self) -> &Aux;

    /// a builder as this one that carries `aux`
    fn with_aux<V>(&self, aux: V) -> WithAux<&Self, V>
    where
        Self: DocBuilder + Sized,
    {
        WithAux { builder: self, aux }
    }

    /// the digits of the integer part of a number by groups of this size,
    /// separated by `_` (`1_000`); 0 for as they are
    fn grouping(&self) -> usize;

    /// the most digits before the point of a floating-point number written in
    /// full: it has an exponent above (`1.0e16`); `usize::MAX` for never
    fn positive_exponent(&self) -> usize;

    /// the most zeros after the point of a floating-point number written in
    /// full: it has an exponent above (`9.0e-5`); `usize::MAX` for never
    fn negative_exponent(&self) -> usize;

    // ============================================================================
    // Text and spaces
    // ============================================================================

    /// nothing
    fn nil<'a>() -> RcDoc<'a, Self::Annot> {
        RcDoc::nil()
    }

    /// `text`, as it is: annotate it for its look (`.annotate(ann)`)
    fn text<'a>(text: impl Into<Cow<'a, str>>) -> RcDoc<'a, Self::Annot> {
        RcDoc::text(text)
    }

    /// a space
    fn space<'a>() -> RcDoc<'a, Self::Annot> {
        RcDoc::space()
    }

    /// a space, or a line break if the group does not fit its width
    fn line<'a>() -> RcDoc<'a, Self::Annot> {
        RcDoc::line()
    }

    /// nothing, or a line break if the group does not fit its width
    fn line_<'a>() -> RcDoc<'a, Self::Annot> {
        RcDoc::line_()
    }

    /// a space, or a line break if the line is too long
    fn softline<'a>() -> RcDoc<'a, Self::Annot> {
        RcDoc::softline()
    }

    /// a line break, always
    fn hardline<'a>() -> RcDoc<'a, Self::Annot> {
        RcDoc::hardline()
    }

    /// `c` between quotes, escaped (`'a'`, `'\\n'`)
    fn character<'a>(c: char) -> RcDoc<'a, Self::Annot> {
        Self::text(match c {
            '\'' => "'\\''".to_string(),
            '\\' => "'\\\\'".to_string(),
            '\n' => "'\\n'".to_string(),
            '\r' => "'\\r'".to_string(),
            '\t' => "'\\t'".to_string(),
            _ => format!("'{c}'"),
        })
    }

    // ============================================================================
    // Numbers
    // ============================================================================

    /// the integer `value` (`-1000`: its sign if it has one, its digits) with
    /// its digits by groups of `grouping`
    fn integer<'a>(&self, value: &BigInt) -> RcDoc<'a, Self::Annot> {
        let written = value.to_string();
        let (sign, digits) = match written.strip_prefix('-') {
            Some(rest) => ("-", rest),
            None => ("", written.as_str()),
        };
        Self::text(format!("{sign}{}", grouped(digits, self.grouping())))
    }

    /// the floating-point number `value` (`-1.5e-7`, `1e16`: its shortest
    /// digits, an `e` and its exponent):
    /// its integer part by groups of `grouping`, an exponent above
    /// `positive_exponent` digits before the point or `negative_exponent`
    /// zeros after it: `1.5`, `1_000.0`, `1.0e16`, `9.0e-5`; always with a
    /// point
    fn decimal<'a>(&self, value: &BigDecimal) -> RcDoc<'a, Self::Annot> {
        let written = value.to_scientific_notation();
        let (number, power) = written.split_once('e').unwrap_or((&written, "0"));
        let power: i64 = power.parse().unwrap_or(0);
        let (sign, number) = match number.strip_prefix('-') {
            Some(rest) => ("-", rest),
            None => ("", number),
        };
        let digits: String = number.chars().filter(char::is_ascii_digit).collect();
        let (first, others) = digits.split_at(1);
        // `d.ddd` times ten to the `power`: `power + 1` digits before the point
        // if it is not negative, `-power - 1` zeros after it if it is
        let in_full = if power >= 0 {
            (power as usize) < self.positive_exponent()
        } else {
            (-power - 1) as usize <= self.negative_exponent()
        };
        let text = if in_full {
            let (integer, fraction) = if power >= 0 {
                let len = power as usize + 1;
                let padded = format!("{digits:0<len$}");
                let (integer, fraction) = padded.split_at(len);
                (integer.to_string(), fraction.to_string())
            } else {
                let zeros = "0".repeat((-power - 1) as usize);
                ("0".to_string(), format!("{zeros}{digits}"))
            };
            let fraction = if fraction.is_empty() { "0" } else { &fraction };
            let integer = grouped(&integer, self.grouping());
            format!("{sign}{integer}.{fraction}")
        } else {
            let others = if others.is_empty() { "0" } else { others };
            format!("{sign}{first}.{others}e{power}")
        };
        RcDoc::text(text)
    }
}

// ============================================================================
// Numbers
// ============================================================================

/// the floating-point number `n` as its shortest digits give it, for
/// `DocBuilder::decimal`: `n` is finite
pub fn shortest(n: impl std::fmt::LowerExp) -> BigDecimal {
    format!("{n:e}")
        .parse()
        .expect("a finite floating-point number")
}

/// `digits` by groups of `size`, from the right, separated by `_`; as they
/// are for 0
fn grouped(digits: &str, size: usize) -> String {
    if size == 0 {
        return digits.to_string();
    }
    let mut res = String::new();
    for (i, c) in digits.chars().rev().enumerate() {
        if i > 0 && i % size == 0 {
            res.push('_');
        }
        res.push(c);
    }
    res.chars().rev().collect()
}

// ============================================================================
// Borrowed
// ============================================================================

/// a builder borrowed builds as the builder
impl<T, Aux> DocBuilder<Aux> for &T
where
    T: DocBuilder<Aux>,
{
    type Annot = T::Annot;

    fn aux(&self) -> &Aux {
        (*self).aux()
    }

    fn grouping(&self) -> usize {
        (*self).grouping()
    }

    fn positive_exponent(&self) -> usize {
        (*self).positive_exponent()
    }

    fn negative_exponent(&self) -> usize {
        (*self).negative_exponent()
    }
}

// ============================================================================
// Carrying something
// ============================================================================

/// `builder`, that carries `aux` (`DocBuilder::with_aux`): it builds as
/// `builder` does
pub struct WithAux<B, V> {
    pub builder: B,
    pub aux: V,
}

impl<B, V> DocBuilder<V> for WithAux<B, V>
where
    B: DocBuilder,
{
    type Annot = <B as DocBuilder>::Annot;

    fn aux(&self) -> &V {
        &self.aux
    }

    fn grouping(&self) -> usize {
        self.builder.grouping()
    }

    fn positive_exponent(&self) -> usize {
        self.builder.positive_exponent()
    }

    fn negative_exponent(&self) -> usize {
        self.builder.negative_exponent()
    }
}
