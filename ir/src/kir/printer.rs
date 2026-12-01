//! Printing of `kir`: a module, its header (`module name@id`, its
//! documentation), then three sections: its type definitions and
//! expression definitions in the order of their ids, the fresh ones `_@id`;
//! its commands, a definition placed by a `define`. A use is shown
//! `name@id`, its name taken from the program (`Names`). Each node builds a
//! document annotated with what each piece is (`Ann`); a `Printer` lays it
//! out and gives each annotation its look.

use crate::kir::{
    Command, CommandKind, Constant, Documented, ExprDef, Expression, Module, Names, Type, TypeDef,
    TypeKind, reference,
};
use crate::sir::printer::{Plain as SirPlain, Printer as SirPrinter, documentation};
use crate::token::printer::character;
use pretty::RcDoc;

pub use crate::printer::{Plain, Pretty, Printer, item, section};

/// what a piece of `kir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the definition: `a@0.0` in `def a@0.0 := …`; the module in its header
    DefinitionVariable,
    /// a use in an expression, the argument of `help`
    ExpressionVariable,
    /// a type: defined and used
    TypeVariable,
    TypeBuiltin,
    Number,
    Character,
    Boolean,
    /// `(** … *)`, the delimiters too
    Documentation,
    /// the title of a section, `(* left out *)`
    Comment,
    /// a node in error, `<error>`
    Error,
}

pub type Doc<'a> = RcDoc<'a, Ann>;

/// printed with `names`: a use only has the id of its definition, its name
/// is there
pub trait PrettyIn {
    /// the annotations of the IR
    type Ann: Copy;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> RcDoc<'a, Self::Ann>
    where
        N: Names + ?Sized;
}

/// `value`, to print with `names`
pub struct In<'a, T, N>
where
    N: ?Sized,
{
    pub value: &'a T,
    pub names: &'a N,
}

impl<T, N> Pretty for In<'_, T, N>
where
    T: PrettyIn,
    N: Names + ?Sized,
{
    type Ann = T::Ann;

    fn pretty(&self) -> RcDoc<'_, T::Ann> {
        self.value.pretty_in(self.names)
    }
}

/// `text` annotated by `ann`
fn text<'a>(text: impl Into<std::borrow::Cow<'a, str>>, ann: Ann) -> Doc<'a> {
    Doc::text(text).annotate(ann)
}

// ============================================================================
// Expressions and types
// ============================================================================

/// `digits` of a number with a point, with its point: `1000` is `1000.0`,
/// `1e30` is `1.0e30`
fn decimal(digits: &str) -> String {
    match digits.find(['e', 'E']) {
        _ if digits.contains('.') => digits.to_string(),
        Some(e) => format!("{}.0{}", &digits[..e], &digits[e..]),
        None => format!("{digits}.0"),
    }
}

/// the integer `n` and the type it is written in
fn number<'a>(n: &impl std::fmt::Display, ty: &str) -> Doc<'a> {
    text(format!("{n}{ty}"), Ann::Number)
}

impl Pretty for Constant {
    type Ann = Ann;

    fn pretty(&self) -> Doc<'_> {
        match self {
            Constant::Bool(b) => text(b.to_string(), Ann::Boolean),
            Constant::Number(n) => number(n, ""),
            Constant::Decimal(d) => text(decimal(&d.to_string()), Ann::Number),
            Constant::I8(n) => number(n, "i8"),
            Constant::I16(n) => number(n, "i16"),
            Constant::I32(n) => number(n, "i32"),
            Constant::I64(n) => number(n, "i64"),
            Constant::I128(n) => number(n, "i128"),
            Constant::Isize(n) => number(n, "isize"),
            Constant::U8(n) => number(n, "u8"),
            Constant::U16(n) => number(n, "u16"),
            Constant::U32(n) => number(n, "u32"),
            Constant::U64(n) => number(n, "u64"),
            Constant::U128(n) => number(n, "u128"),
            Constant::Usize(n) => number(n, "usize"),
            Constant::F32(bits) => text(decimal(&format!("{bits:?}")) + "f32", Ann::Number),
            Constant::F64(bits) => text(decimal(&format!("{bits:?}")) + "f64", Ann::Number),
            Constant::Character(c) => text(character(*c), Ann::Character),
        }
    }
}

/// `e : T` always between parentheses: no precedence to know when they can go
impl PrettyIn for Expression {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        match self {
            Expression::Variable(var) => text(reference(names, var.value), Ann::ExpressionVariable),
            Expression::Constant(c) => c.value.pretty(),
            Expression::Typed { expr, ty } => text("(", Ann::Operator)
                .append(expr.pretty_in(names))
                .append(Doc::space())
                .append(text(":", Ann::Operator))
                .append(Doc::space())
                .append(ty.pretty_in(names))
                .append(text(")", Ann::Operator)),
            Expression::Error(_) => text("<error>", Ann::Error),
        }
    }
}

impl PrettyIn for Type {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        match self.kind() {
            TypeKind::Builtin(b) => text(b.value.source_name(), Ann::TypeBuiltin),
            TypeKind::Variable(var) => text(reference(names, var.value), Ann::TypeVariable),
            TypeKind::Error(_) => text("<error>", Ann::Error),
        }
    }
}

// ============================================================================
// Definitions
// ============================================================================

/// the documentation of a definition, if it has one
fn doc_of<'a>(def: &'a impl Documented) -> Option<Doc<'a>> {
    let doc = def.doc();
    (!doc.is_empty()).then(|| documentation(doc, Ann::Documentation))
}

/// an item: its documentation, `def name@id [: ty] := body`
impl PrettyIn for ExprDef {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        let ty = match self.ty() {
            Some(ty) => Doc::line()
                .append(text(":", Ann::Operator))
                .append(Doc::space())
                .append(ty.pretty_in(names))
                .nest(4)
                .group(),
            None => Doc::nil(),
        };
        let content = text(reference(names, self.id()), Ann::DefinitionVariable)
            .append(ty)
            .append(Doc::space())
            .append(text(":=", Ann::Operator))
            .append(
                Doc::line()
                    .append(self.body().pretty_in(names).group())
                    .nest(2),
            );
        item(doc_of(self), text("def", Ann::Keyword), content)
    }
}

/// an item: its documentation, `type name@id := ty`
impl PrettyIn for TypeDef {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        let content = text(reference(names, self.id()), Ann::TypeVariable)
            .append(Doc::space())
            .append(text(":=", Ann::Operator))
            .append(
                Doc::softline()
                    .append(self.ty().pretty_in(names).group())
                    .nest(2),
            );
        item(doc_of(self), text("type", Ann::Keyword), content)
    }
}

// ============================================================================
// Commands and module
// ============================================================================

/// a definition by its id; a command left out `(* left out *)`, then its
/// `sir`
impl PrettyIn for Command {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        let (keyword, content) = match self.kind() {
            CommandKind::DefineType(id) => {
                ("define", text(reference(names, *id), Ann::TypeVariable))
            }
            CommandKind::DefineExpr(id) => (
                "define",
                text(reference(names, *id), Ann::DefinitionVariable),
            ),
            CommandKind::Eval(id) => ("eval", text(reference(names, *id), Ann::ExpressionVariable)),
            CommandKind::TypeOf(id) => (
                "typeof",
                text(reference(names, *id), Ann::ExpressionVariable),
            ),
            CommandKind::HelpType(var) => (
                "help type",
                text(reference(names, var.value), Ann::TypeVariable),
            ),
            CommandKind::HelpExpr(var) => (
                "help expr",
                text(reference(names, var.value), Ann::ExpressionVariable),
            ),
            // shortcut: its `sir` without look, a document of another IR;
            // annotated as a whole once a theme can render both
            CommandKind::LeftOut(cmd) => {
                return text("(* left out *)", Ann::Comment)
                    .append(Doc::space())
                    .append(Doc::text(SirPlain.string_of(cmd.as_ref())));
            }
        };
        item(None, text(keyword, Ann::Keyword), content)
    }
}

/// its header, then its sections `types`, `expressions`, `commands`, a blank
/// line between them
impl PrettyIn for Module {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        let header = text("module", Ann::Keyword)
            .append(Doc::space())
            .append(text(
                format!("{}@{}", self.name(), self.id()),
                Ann::DefinitionVariable,
            ));
        let header = match doc_of(self) {
            Some(doc) => header.append(Doc::hardline()).append(doc),
            None => header,
        };
        let sections = [
            section(
                "types",
                Ann::Comment,
                self.types().iter().map(|def| def.pretty_in(names)),
            ),
            section(
                "expressions",
                Ann::Comment,
                self.exprs().iter().map(|def| def.pretty_in(names)),
            ),
            section(
                "commands",
                Ann::Comment,
                self.commands().iter().map(|cmd| cmd.pretty_in(names)),
            ),
        ];
        sections.into_iter().fold(header, |doc, section| {
            doc.append(Doc::hardline())
                .append(Doc::hardline())
                .append(section)
        })
    }
}
