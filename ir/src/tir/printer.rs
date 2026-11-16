//! Printing of `tir`: a module as `kir`, its header, then its sections
//! `types`, `expressions`, `commands`; each definition with its type as given
//! (`TypeAnnotation`), an expression without `e : T` (its type is on the
//! node). A use is shown `name@id`, its name taken from the program
//! (`Names`). Each node builds a document annotated with what each piece is
//! (`Ann`); a `Printer` lays it out and its `Theme` gives each annotation its
//! look.

use crate::kir::reference;
use crate::sir::printer::documentation;
use crate::tir::{
    Command, Constant, Documented, ExprDef, Expression, Module, Named as _, Names, TypeAnnotation,
    TypeDef,
};
use crate::token::printer::character;
use pretty::RcDoc;

pub use crate::common::{Plain, Pretty, Printer, Theme, item, section};
pub use crate::kir::printer::{In, PrettyIn};

/// what a piece of `tir` is
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ann {
    Keyword,
    Operator,
    /// the definition: `a@0.0` in `def a@0.0 := …`; the module in its header
    DefVar,
    /// a use in an expression, the argument of `help expr`
    ExprVar,
    /// a type: defined and used
    TyVar,
    BuiltinType,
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

/// `c`: a constant of `kir`, kept by `tir`
fn constant(c: &Constant) -> Doc<'_> {
    match c {
        Constant::Bool(b) => text(b.value.to_string(), Ann::Boolean),
        Constant::Number(n) => text(n.value.to_string(), Ann::Number),
        Constant::Character(c) => text(character(c.value), Ann::Character),
    }
}

impl PrettyIn for Expression {
    type Ann = Ann;

    fn pretty_in<'a, N>(&'a self, names: &'a N) -> Doc<'a>
    where
        N: Names + ?Sized,
    {
        match self {
            Expression::Constant(c) => constant(c),
            Expression::Variable(var, _) => text(reference(names, var.value), Ann::ExprVar),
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
            TypeAnnotation::Builtin(b) => text(b.value.source_name(), Ann::BuiltinType),
            TypeAnnotation::Variable(var) => text(reference(names, var.value), Ann::TyVar),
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
        let content = text(reference(names, self.id()), Ann::DefVar)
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
        let content = text(reference(names, self.id()), Ann::TyVar)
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
            Command::DefineType(id) => ("define", text(reference(names, *id), Ann::TyVar)),
            Command::DefineExpr(id) => ("define", text(reference(names, *id), Ann::DefVar)),
            Command::Eval(id) => ("eval", text(reference(names, *id), Ann::ExprVar)),
            Command::TypeOf(id) => ("typeof", text(reference(names, *id), Ann::ExprVar)),
            Command::HelpType(var) => ("help type", text(reference(names, var.value), Ann::TyVar)),
            Command::HelpExpr(var) => {
                ("help expr", text(reference(names, var.value), Ann::ExprVar))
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
            .append(text(format!("{}@{}", self.name(), self.id()), Ann::DefVar));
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
