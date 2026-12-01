//! Printing of `tir`: a module as `kir`, its header, then its sections
//! `types`, `expressions`, `commands`; each definition with its type as given
//! (`TypeAnnotation`), an expression without `e : T` (its type is on the
//! node). A use is shown `name@id`, its name taken from the program
//! (`Names`). Each node builds a document annotated with what each piece is
//! (`Ann`); a `Printer` lays it out and gives each annotation its
//! look.

use crate::kir::reference;
use crate::sir::printer::documentation;
use crate::tir::{
    Command, Constant, Documented, ExprDef, Expression, Module, Names, TypeAnnotation, TypeDef,
};
use crate::token::printer::character;
use pretty::RcDoc;

pub use crate::kir::printer::{In, PrettyIn};
pub use crate::printer::{Plain, Pretty, Printer, item, section};

/// what a piece of `tir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the definition: `a@0.0` in `def a@0.0 := …`; the module in its header
    DefinitionVariable,
    /// a use in an expression, the argument of `help expr`
    ExpressionVariable,
    /// a type: defined and used
    TypeVariable,
    TypeBuiltin,
    Number,
    Character,
    Boolean,
    /// `(** … *)`, the delimiters too
    Documentation,
    /// the title of a section
    Comment,
}

pub type Doc<'a> = RcDoc<'a, Ann>;

/// `text` annotated by `ann`
fn text<'a>(text: impl Into<std::borrow::Cow<'a, str>>, ann: Ann) -> Doc<'a> {
    Doc::text(text).annotate(ann)
}

/// the documentation of a definition, if it has one
fn doc_of<D>(def: &D) -> Option<Doc<'_>>
where
    D: Documented,
{
    let doc = def.doc();
    (!doc.is_empty()).then(|| documentation(doc, Ann::Documentation))
}

// ============================================================================
// Expressions and types
// ============================================================================

/// `c`: a constant
fn constant(c: &Constant) -> Doc<'_> {
    match c {
        Constant::Bool(b) => text(b.to_string(), Ann::Boolean),
        Constant::I8(n) => text(n.to_string(), Ann::Number),
        Constant::I16(n) => text(n.to_string(), Ann::Number),
        Constant::I32(n) => text(n.to_string(), Ann::Number),
        Constant::I64(n) => text(n.to_string(), Ann::Number),
        Constant::I128(n) => text(n.to_string(), Ann::Number),
        Constant::Isize(n) => text(n.to_string(), Ann::Number),
        Constant::U8(n) => text(n.to_string(), Ann::Number),
        Constant::U16(n) => text(n.to_string(), Ann::Number),
        Constant::U32(n) => text(n.to_string(), Ann::Number),
        Constant::U64(n) => text(n.to_string(), Ann::Number),
        Constant::U128(n) => text(n.to_string(), Ann::Number),
        Constant::Usize(n) => text(n.to_string(), Ann::Number),
        Constant::F32(n) => text(format!("{n:?}"), Ann::Number),
        Constant::F64(n) => text(format!("{n:?}"), Ann::Number),
        Constant::Character(c) => text(character(*c), Ann::Character),
    }
}

impl PrettyIn for Expression {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        match self {
            Expression::Constant(c) => constant(&c.value),
            Expression::Variable(var, _) => {
                text(reference(names, var.value), Ann::ExpressionVariable)
            }
        }
    }
}

impl PrettyIn for TypeAnnotation {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        match self {
            TypeAnnotation::Builtin(b) => text(b.value.source_name(), Ann::TypeBuiltin),
            TypeAnnotation::Variable(var) => text(reference(names, var.value), Ann::TypeVariable),
        }
    }
}

// ============================================================================
// Definitions
// ============================================================================

/// an item: its documentation, `def name@id : ty := body`
impl PrettyIn for ExprDef {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        let ty = Doc::line()
            .append(text(":", Ann::Operator))
            .append(Doc::space())
            .append(self.annotation().pretty_in(names))
            .nest(4)
            .group();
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

/// a definition by its id
impl PrettyIn for Command {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        let (keyword, content) = match self {
            Command::DefineType(id) => ("define", text(reference(names, *id), Ann::TypeVariable)),
            Command::DefineExpr(id) => (
                "define",
                text(reference(names, *id), Ann::DefinitionVariable),
            ),
            Command::Eval(id) => ("eval", text(reference(names, *id), Ann::ExpressionVariable)),
            Command::TypeOf(id) => (
                "typeof",
                text(reference(names, *id), Ann::ExpressionVariable),
            ),
            Command::HelpType(var) => (
                "help type",
                text(reference(names, var.value), Ann::TypeVariable),
            ),
            Command::HelpExpr(var) => (
                "help expr",
                text(reference(names, var.value), Ann::ExpressionVariable),
            ),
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
