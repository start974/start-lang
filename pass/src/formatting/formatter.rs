//! The implementation of `Formatting`, node by node: every token has its
//! comments formatted.

use super::Formatting;
use crate::lexing::Lexing as _;
use crate::lowering::Lowering as _;
use crate::parsing::Parsing as _;
use ir::builtin::Integer;
use ir::builtin::Type as BuiltinType;
use ir::location::{FileKind, SourceId};
use ir::pir::command;
use ir::pir::definition;
use ir::pir::definition::{EqDef, TypedBy};
use ir::pir::expression::Colon;
use ir::pir::expression::parenthesis::{LParen, Paren, RParen};
use ir::pir::file::{self, EndOfInput};
use ir::pir::printer::{PLAIN, Printer as _};
use ir::pir::{
    self, Command, DefinitionName, Expression, ExpressionName, Literal, Pattern, Type, TypeName,
};
use ir::sir::{Block, Documentation};
use ir::token::{Comment, DocComment, Number, Token, Trivia};

// ===========================================================================
// File
// ===========================================================================

impl Formatting for pir::File {
    fn format(self) -> Self {
        match self {
            pir::File::Code(file) => file.format().into(),
            pir::File::Sandbox(file) => file.format().into(),
        }
    }
}

impl Formatting for file::Code {
    fn format(self) -> Self {
        file::Code {
            commands: self.commands.into_iter().map(Formatting::format).collect(),
            end: self.end.map(Formatting::format),
            ..self
        }
    }
}

impl Formatting for file::code::Command {
    fn format(self) -> Self {
        match self {
            file::code::Command::ExpressionDefinition(command) => command.format().into(),
            file::code::Command::TypeDefinition(command) => command.format().into(),
            file::code::Command::Main(command) => command.format().into(),
        }
    }
}

impl Formatting for file::Sandbox {
    fn format(self) -> Self {
        file::Sandbox {
            commands: self.commands.into_iter().map(Formatting::format).collect(),
            end: self.end.map(Formatting::format),
            ..self
        }
    }
}

// ===========================================================================
// Command
// ===========================================================================

impl Formatting for Command {
    fn format(self) -> Self {
        match self {
            Command::ExpressionDefinition(command) => command.format().into(),
            Command::TypeDefinition(command) => command.format().into(),
            Command::Eval(command) => command.format().into(),
            Command::TypeOf(command) => command.format().into(),
            Command::Help(command) => command.format().into(),
        }
    }
}

// ===========================================================================
// Main
// ===========================================================================

impl Formatting for command::Main {
    fn format(self) -> Self {
        command::Main {
            keyword: command_keyword(self.keyword),
            def: Box::new(self.def.format()),
        }
    }
}

impl Formatting for definition::Main {
    fn format(self) -> Self {
        definition::Main {
            colon: self.colon.format(),
            ty: self.ty.format(),
            eq_def: self.eq_def.format(),
            body: self.body.format(),
        }
    }
}

// ===========================================================================
// Definition
// ===========================================================================

impl Formatting for command::Definition {
    fn format(self) -> Self {
        command::Definition {
            keyword: command_keyword(self.keyword),
            def: Box::new(self.def.format()),
        }
    }
}

// ===========================================================================
// Type
// ===========================================================================

impl Formatting for command::Type {
    fn format(self) -> Self {
        command::Type {
            keyword: command_keyword(self.keyword),
            def: Box::new(self.def.format()),
        }
    }
}

// ===========================================================================
// Eval
// ===========================================================================

impl Formatting for command::Eval {
    fn format(self) -> Self {
        command::Eval {
            keyword: command_keyword(self.keyword),
            expr: Box::new(self.expr.format()),
        }
    }
}

// ===========================================================================
// Check
// ===========================================================================

impl Formatting for command::Check {
    fn format(self) -> Self {
        command::Check {
            keyword: command_keyword(self.keyword),
            expr: Box::new(self.expr.format()),
        }
    }
}

// ===========================================================================
// Help
// ===========================================================================

impl Formatting for command::Help {
    fn format(self) -> Self {
        command::Help {
            keyword: command_keyword(self.keyword),
            var: Box::new(self.var.format()),
        }
    }
}

// ===========================================================================
// Expression definition
// ===========================================================================

impl Formatting for definition::Expression {
    fn format(self) -> Self {
        definition::Expression {
            pattern: self.pattern.format(),
            typed_by: self.typed_by.map(Formatting::format),
            eq_def: self.eq_def.format(),
            body: self.body.format(),
        }
    }
}

impl Formatting for TypedBy {
    fn format(self) -> Self {
        TypedBy {
            colon: self.colon.format(),
            ty: self.ty.format(),
        }
    }
}

// ===========================================================================
// Type definition
// ===========================================================================

impl Formatting for definition::Type {
    fn format(self) -> Self {
        definition::Type {
            name: self.name.format(),
            eq_def: self.eq_def.format(),
            ty: self.ty.format(),
        }
    }
}

// ===========================================================================
// Pattern
// ===========================================================================

impl Formatting for Pattern {
    fn format(self) -> Self {
        match self {
            Pattern::Variable(var) => Pattern::Variable(var.format()),
        }
    }
}

// ===========================================================================
// Type (of an expression)
// ===========================================================================

impl Formatting for Type {
    fn format(self) -> Self {
        match self {
            Type::Builtin(builtin) => Type::Builtin(builtin.format()),
            Type::Variable(var) => Type::Variable(var.format()),
        }
    }
}

// ===========================================================================
// Expression
// ===========================================================================

/// the useless parentheses removed, inside out
impl Formatting for Expression {
    fn format(self) -> Self {
        match self {
            Expression::Variable(var) => Expression::Variable(var.format()),
            Expression::Literal(literal) => Expression::Literal(literal.format()),
            Expression::Paren(paren) => parenthesized(paren, false),
            Expression::Typed { expr, colon, ty } => Expression::Typed {
                // a typed expression keeps its parentheses here: `(e : A) : B`
                expr: Box::new(match *expr {
                    Expression::Paren(paren) => parenthesized(paren, true),
                    expr @ (Expression::Variable(_)
                    | Expression::Literal(_)
                    | Expression::Typed { .. }) => expr.format(),
                }),
                colon: colon.format(),
                ty: ty.format(),
            },
        }
    }
}

/// `paren` with its content formatted, kept if a comment is written before one
/// of them or if `typed_kept` and its content is a typed expression; its
/// content alone otherwise
fn parenthesized(paren: Paren<Box<Expression>>, typed_kept: bool) -> Expression {
    let inner = paren.inner.format();
    let needed = typed_kept && matches!(inner, Expression::Typed { .. });
    if needed || paren.l_paren.has_comment() || paren.r_paren.has_comment() {
        Expression::Paren(Paren {
            l_paren: paren.l_paren.format(),
            inner: Box::new(inner),
            r_paren: paren.r_paren.format(),
        })
    } else {
        inner
    }
}

// ===========================================================================
// Literal
// ===========================================================================

/// a number in its base, grouped again
impl Formatting for Literal {
    fn format(self) -> Self {
        match self {
            Literal::Number(n) => {
                let suffix = n.suffix.map_or("", Integer::source_name);
                let digits = &n.text[..n.text.len() - suffix.len()];
                Literal::Number(Number {
                    text: number(digits) + suffix,
                    ..n
                })
            }
            literal @ (Literal::Bool(_) | Literal::Decimal(_) | Literal::Character(_)) => literal,
        }
    }
}

// ===========================================================================
// Token
// ===========================================================================

/// the comments before and after formatted, then its value; the blank lines
/// are none before a comment
impl<T> Formatting for Token<T>
where
    T: Formatting,
{
    fn format(self) -> Self {
        let mut token = self.map_trivia(Formatting::format).map(Formatting::format);
        let mut leading = token.take_leading();
        if leading.len() > 1 && matches!(leading.first(), Some(Trivia::BlankLines(_))) {
            leading.remove(0);
        }
        token.set_leading(leading);
        token
    }
}

/// the keyword of a command: as a token, its blank lines kept (as one) even
/// before a comment, to separate the commands
fn command_keyword<T>(token: Token<T>) -> Token<T>
where
    T: Formatting,
{
    token.map_trivia(Formatting::format).map(Formatting::format)
}

/// a value with nothing to format in it: a keyword, a symbol, a name
macro_rules! unchanged {
    ($($ty:ty),* $(,)?) => {
        $(
            impl Formatting for $ty {
                fn format(self) -> Self {
                    self
                }
            }
        )*
    };
}

unchanged!(
    command::definition::Keyword,
    command::ty::Keyword,
    command::main::Keyword,
    command::eval::Keyword,
    command::check::Keyword,
    command::help::Keyword,
    Colon,
    EqDef,
    LParen,
    RParen,
    EndOfInput,
    DefinitionName,
    ExpressionName,
    TypeName,
    BuiltinType,
);

// ===========================================================================
// Trivia
// ===========================================================================

impl Formatting for Trivia {
    fn format(self) -> Self {
        match self {
            Trivia::Comment(comment) => Comment(text(comment.lines())).into(),
            Trivia::DocComment(doc) => {
                let markdown = doc.lower().get();
                DocComment::Markdown(documentation(markdown)).into()
            }
            Trivia::BlankLines(_) => Trivia::BlankLines(1),
        }
    }
}

// ===========================================================================
// Documentation
// ===========================================================================

/// `doc` with each block of startlang (no tag, or `startlang`) formatted,
/// without its tag
fn documentation(doc: Documentation) -> Documentation {
    Documentation::new(blocks(doc.blocks().to_vec()))
}

/// `blocks`, the blocks of startlang inside a quote or a list too formatted
fn blocks(blocks: Vec<Block>) -> Vec<Block> {
    blocks
        .into_iter()
        .map(|block| match block {
            Block::Code { lang, text } if lang.as_deref().is_none_or(|l| l == "startlang") => {
                Block::Code {
                    lang: None,
                    text: code(&text).unwrap_or(text),
                }
            }
            Block::Quote(inner) => Block::Quote(self::blocks(inner)),
            Block::List {
                start,
                items,
                loose,
            } => Block::List {
                start,
                items: items.into_iter().map(self::blocks).collect(),
                loose,
            },
            block @ (Block::Paragraph(_)
            | Block::Heading { .. }
            | Block::Rule
            | Block::Code { .. }
            | Block::Html(_)
            | Block::Raw(_)) => block,
        })
        .collect()
}

/// `text`, a sandbox, formatted; `None` if it has an error: kept as written
fn code(text: &str) -> Option<String> {
    let tokens = Result::from(text.lex(SourceId::Unknown, FileKind::Sandbox)).ok()?;
    let file = Result::from(tokens.parse()).ok()?;
    Some(format!("{}\n", PLAIN.string_of(&file.format()).trim_end()))
}

/// the text of a comment made of `lines`: one space after the opening and
/// before the closing; nothing for no line
fn text(lines: Vec<String>) -> String {
    if lines.is_empty() {
        String::new()
    } else {
        format!(" {} ", lines.join("\n"))
    }
}

// ===========================================================================
// Number
// ===========================================================================

/// `text` of a number, its base kept: the prefix and the digits in lowercase,
/// the `_` written again from the right, by 3 in decimal and octal, by 4 in
/// hexadecimal and binary
fn number(text: &str) -> String {
    let lower = text.to_lowercase();
    let (prefix, group) = match lower.get(..2) {
        Some(prefix @ ("0x" | "0b")) => (prefix, 4),
        Some(prefix @ "0o") => (prefix, 3),
        _ => ("", 3),
    };
    let digits: Vec<char> = lower[prefix.len()..]
        .chars()
        .filter(|&c| c != '_')
        .collect();
    let mut grouped = String::from(prefix);
    for (i, digit) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(group) {
            grouped.push('_');
        }
        grouped.push(*digit);
    }
    grouped
}
