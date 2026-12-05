//! `Printer`, `Pretty`, `item`, `section`: shared by every IR

use ir::printer::{Annotation, DocBuilder, Pretty, Printer};
use pretty::RcDoc;
use std::fmt;

/// writes each piece as `[ann|text]`, at its width
struct Brackets(usize);

impl Printer for Brackets {
    fn width(&self) -> usize {
        self.0
    }

    fn write(&self, ann: &Annotation, text: &str, out: &mut impl fmt::Write) -> fmt::Result {
        let ann = if *ann == Annotation::Keyword {
            "kw"
        } else {
            "name"
        };
        write!(out, "[{ann}|{text}]")
    }
}

impl DocBuilder for Brackets {
    fn aux(&self) -> &() {
        &()
    }

    fn grouping(&self) -> usize {
        0
    }

    fn positive_exponent(&self) -> usize {
        16
    }

    fn negative_exponent(&self) -> usize {
        3
    }
}

/// `Eval x`, `x` a name in the keyword
struct Eval;

impl<Builder> Pretty<Builder> for Eval
where
    Builder: DocBuilder,
{
    fn pretty(&self, _: &Builder) -> RcDoc<'_, Annotation> {
        let eval = Numbers::text("Eval")
            .annotate(Annotation::Keyword)
            .append(Numbers::text(" ").annotate(Annotation::Keyword))
            .append(Numbers::text("x").annotate(Annotation::DefinitionVariable));
        eval.annotate(Annotation::Keyword)
            .append(Numbers::text("."))
    }
}

fn printer(width: usize) -> Brackets {
    Brackets(width)
}

#[test]
fn pieces_written_by_the_theme() {
    assert_eq!(printer(80).string_of(&Eval), "[kw|Eval][kw| ][name|x].");
}

#[test]
fn laid_out_at_the_width() {
    let doc: RcDoc<'_, Annotation> = RcDoc::text("a")
        .append(RcDoc::line())
        .append(RcDoc::text("b"))
        .group();
    let printed = |width| {
        let mut out = String::new();
        printer(width).render(&doc, &mut out).unwrap();
        out
    };
    assert_eq!(printed(80), "a b");
    assert_eq!(printed(2), "a\nb");
}

#[test]
fn a_printer_borrowed_prints_as_the_printer() {
    /// `Eval` printed by any printer, taken by value
    fn printed<P>(printer: P) -> String
    where
        P: Printer,
    {
        printer.string_of(&Eval)
    }

    let printer = printer(80);
    assert_eq!(printed(&printer), printer.string_of(&Eval));
    assert_eq!(
        format!("{}", printer.display(&Eval)),
        "[kw|Eval][kw| ][name|x]."
    );
    // on stdout and stderr: only that they write
    printer.println(&Eval);
    printer.eprintln(&Eval);
}

// ============================================================================
// DocBuilder
// ============================================================================

/// a builder that wants the digits of the numbers by groups of `.0`, an
/// exponent above `.1` digits before the point or `.2` zeros after it
struct Numbers(usize, usize, usize);

impl DocBuilder for Numbers {
    fn aux(&self) -> &() {
        &()
    }

    fn grouping(&self) -> usize {
        self.0
    }

    fn positive_exponent(&self) -> usize {
        self.1
    }

    fn negative_exponent(&self) -> usize {
        self.2
    }
}

/// no exponent: the most digits and zeros there can be
const NEVER: usize = usize::MAX;

/// no groups, the exponents of Rust
const RUST: Numbers = Numbers(0, 16, 3);

/// `doc` written at width 80, without its annotations
fn written(doc: RcDoc<'_, Annotation>) -> String {
    let mut text = String::new();
    doc.render_fmt(80, &mut text).expect("writing to a String");
    text
}

#[test]
fn text_and_layout_built_by_the_builder() {
    let doc = Numbers::text("def")
        .annotate(Annotation::Keyword)
        .append(Numbers::space())
        .append(Numbers::text("a").annotate(Annotation::DefinitionVariable));
    assert_eq!(written(doc), "def a");
    assert_eq!(written(Numbers::nil()), "");
    // a group that fits is on one line, a hard line is a line break
    let line = Numbers::text("a")
        .annotate(Annotation::DefinitionVariable)
        .append(Numbers::line())
        .append(Numbers::text("b").annotate(Annotation::DefinitionVariable))
        .group();
    assert_eq!(written(line), "a b");
    let hard = Numbers::text("a")
        .annotate(Annotation::DefinitionVariable)
        .append(Numbers::hardline())
        .append(Numbers::text("b").annotate(Annotation::DefinitionVariable));
    assert_eq!(written(hard.nest(2)), "a\n  b");
}

#[test]
fn an_integer_by_groups_with_its_sign_and_suffix() {
    let by = |size: usize, digits: &str| {
        written(
            Numbers(size, NEVER, NEVER)
                .integer(&digits.parse().unwrap())
                .annotate(Annotation::DefinitionVariable),
        )
    };
    assert_eq!(by(3, "1234567"), "1_234_567");
    assert_eq!(by(3, "-1000"), "-1_000");
    assert_eq!(by(3, "100"), "100");
    assert_eq!(by(2, "1234567"), "1_23_45_67");
    // as they are for 0
    assert_eq!(by(0, "1234567"), "1234567");
}

/// `scientific` written by default: the exponents of Rust, no groups
fn rust(scientific: &str) -> String {
    written(
        RUST.decimal(&scientific.parse().unwrap())
            .annotate(Annotation::DefinitionVariable),
    )
}

#[test]
fn a_decimal_with_a_point_always() {
    assert_eq!(rust("1.5e0"), "1.5");
    assert_eq!(rust("1e0"), "1.0");
    assert_eq!(rust("1e3"), "1000.0");
    assert_eq!(rust("1.2345e2"), "123.45");
    assert_eq!(rust("-1.5e0"), "-1.5");
    assert_eq!(rust("1.5e-1"), "0.15");
    assert_eq!(rust("1e-4"), "0.0001");
    assert_eq!(rust("0e0"), "0.0");
    assert_eq!(rust("1e30"), "1.0e30");
}

#[test]
fn a_decimal_has_an_exponent_above_some_digits_before_the_point() {
    assert_eq!(rust("9.9e15"), "9900000000000000.0");
    assert_eq!(rust("1e16"), "1.0e16");
    let positive = |scientific: &str| {
        written(
            Numbers(0, 3, NEVER)
                .decimal(&scientific.parse().unwrap())
                .annotate(Annotation::DefinitionVariable),
        )
    };
    assert_eq!(positive("9.99e2"), "999.0");
    assert_eq!(positive("1e3"), "1.0e3");
    let never = |scientific: &str| {
        written(
            Numbers(0, NEVER, NEVER)
                .decimal(&scientific.parse().unwrap())
                .annotate(Annotation::DefinitionVariable),
        )
    };
    assert_eq!(never("1e20"), "100000000000000000000.0");
}

#[test]
fn a_decimal_has_an_exponent_above_some_zeros_after_the_point() {
    assert_eq!(rust("1e-4"), "0.0001");
    assert_eq!(rust("9e-5"), "9.0e-5");
    let negative = |scientific: &str| {
        written(
            Numbers(0, NEVER, 1)
                .decimal(&scientific.parse().unwrap())
                .annotate(Annotation::DefinitionVariable),
        )
    };
    assert_eq!(negative("1.5e-2"), "0.015");
    assert_eq!(negative("1.5e-3"), "1.5e-3");
    // the other side does not matter
    let large = |scientific: &str| {
        written(
            Numbers(0, 2, NEVER)
                .decimal(&scientific.parse().unwrap())
                .annotate(Annotation::DefinitionVariable),
        )
    };
    assert_eq!(large("1.5e-7"), "0.00000015");
    assert_eq!(large("1e2"), "1.0e2");
}

#[test]
fn the_integer_part_of_a_decimal_by_groups() {
    let grouped = |scientific: &str| {
        written(
            Numbers(3, 16, 3)
                .decimal(&scientific.parse().unwrap())
                .annotate(Annotation::DefinitionVariable),
        )
    };
    assert_eq!(grouped("1.2345678e6"), "1_234_567.8");
    assert_eq!(grouped("1e3"), "1_000.0");
    // the fraction is not
    assert_eq!(grouped("1.23456e-1"), "0.123456");
}

#[test]
fn a_builder_that_carries_something_builds_as_the_builder_does() {
    let names = "the names of the program";
    let base = Numbers(3, 16, 3);
    let with = base.with_aux(names);
    // what it carries, `()` for the builder it comes from
    assert_eq!(*DocBuilder::<&str>::aux(&with), names);
    assert_eq!(*DocBuilder::<()>::aux(&base), ());
    // the settings of the builder it holds
    assert_eq!(
        written(
            with.integer(&1_234_567.into())
                .annotate(Annotation::DefinitionVariable)
        ),
        "1_234_567"
    );
    assert_eq!(
        written(
            with.decimal(&"1e16".parse().unwrap())
                .annotate(Annotation::DefinitionVariable)
        ),
        "1.0e16"
    );
    assert_eq!(
        written(RcDoc::text("a").annotate(Annotation::DefinitionVariable)),
        "a"
    );
}

#[test]
fn a_character_between_quotes_escaped() {
    let written = |c| written(Numbers::character(c));
    assert_eq!(written('a'), "'a'");
    assert_eq!(written('\''), "'\\''");
    assert_eq!(written('\\'), "'\\\\'");
    assert_eq!(written('\n'), "'\\n'");
    assert_eq!(written('\t'), "'\\t'");
}

#[test]
fn the_primitive_types_print_as_the_builder_wants_them() {
    let b = Numbers(3, 16, 3);
    assert_eq!(written(true.pretty(&b)), "true");
    assert_eq!(written('\n'.pretty(&b)), "'\\n'");
    assert_eq!(written((-1234567i32).pretty(&b)), "-1_234_567");
    assert_eq!(written(u8::MAX.pretty(&b)), "255");
    assert_eq!(
        written(i128::MIN.pretty(&b)).replace('_', ""),
        i128::MIN.to_string()
    );
    assert_eq!(written(1.5f32.pretty(&b)), "1.5");
    assert_eq!(written(1e16f64.pretty(&b)), "1.0e16");
    // the numbers of any size
    let big: num_bigint::BigInt = "-1234567".parse().unwrap();
    assert_eq!(written(big.pretty(&b)), "-1_234_567");
    assert_eq!(written(big.magnitude().pretty(&b)), "1_234_567");
    let decimal: bigdecimal::BigDecimal = "1000.5".parse().unwrap();
    assert_eq!(written(decimal.pretty(&b)), "1_000.5");
}
