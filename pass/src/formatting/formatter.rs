//! The implementation of `Formatting`, node by node: every token has its
//! comments formatted.

use super::Formatting;
use crate::lexing::Lexing as _;
use crate::lowering::Lowering as _;
use crate::parsing::Parsing as _;
use ir::builtin::Integer;
use ir::location::{FileKind, SourceId};
use ir::pir::expression::UnOp;
use ir::pir::expression::definition::TypedBy;
use ir::pir::expression::parenthesis::Paren;
use ir::pir::printer::{Plain, Printer as _};
use ir::pir::{
    self, Command, Constant, Expression, ExpressionDefinition, Pattern, Type, TypeDefinition,
};
use ir::sir::{Block, Documentation};
use ir::token::{Comment, DocComment, Number, Token, Trivia};

impl Formatting for pir::File {
    fn format(self) -> Self {
        pir::File {
            commands: self.commands.into_iter().map(Formatting::format).collect(),
            end: self.end.map(Formatting::format),
            ..self
        }
    }
}

impl Formatting for Command {
    fn format(self) -> Self {
        match self {
            Command::ExpressionDefinition { keyword, def } => Command::ExpressionDefinition {
                keyword: keyword.format(),
                def: Box::new(def.format()),
            },
            Command::TypeDefinition { keyword, def } => Command::TypeDefinition {
                keyword: keyword.format(),
                def: Box::new(def.format()),
            },
            Command::Eval { keyword, expr } => Command::Eval {
                keyword: keyword.format(),
                expr: Box::new(expr.format()),
            },
            Command::TypeOf { keyword, expr } => Command::TypeOf {
                keyword: keyword.format(),
                expr: Box::new(expr.format()),
            },
            Command::Help { keyword, var } => Command::Help {
                keyword: keyword.format(),
                var: Box::new(var.format()),
            },
        }
    }
}

impl Formatting for ExpressionDefinition {
    fn format(self) -> Self {
        ExpressionDefinition {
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

impl Formatting for TypeDefinition {
    fn format(self) -> Self {
        TypeDefinition {
            name: self.name.format(),
            eq_def: self.eq_def.format(),
            ty: self.ty.format(),
        }
    }
}

impl Formatting for Pattern {
    fn format(self) -> Self {
        match self {
            Pattern::Variable(var) => Pattern::Variable(var.format()),
        }
    }
}

impl Formatting for Type {
    fn format(self) -> Self {
        match self {
            Type::Builtin(builtin) => Type::Builtin(builtin.format()),
            Type::Variable(var) => Type::Variable(var.format()),
        }
    }
}

/// the useless parentheses and the double minus removed, inside out
impl Formatting for Expression {
    fn format(self) -> Self {
        match self {
            Expression::Variable(var) => Expression::Variable(var.format()),
            Expression::Constant(constant) => Expression::Constant(constant.format()),
            Expression::Paren(paren) => parenthesized(paren, false),
            Expression::UnOp { op, expr } => unary(op, *expr),
            Expression::Typed { expr, colon, ty } => Expression::Typed {
                // a typed expression keeps its parentheses here: `(e : A) : B`
                expr: Box::new(match *expr {
                    Expression::Paren(paren) => parenthesized(paren, true),
                    expr => expr.format(),
                }),
                colon: colon.format(),
                ty: ty.format(),
            },
        }
    }
}

/// `op expr` with `expr` formatted: `--e` is `e`, unless a comment is written
/// before one of the operators
fn unary(op: Token<UnOp>, expr: Expression) -> Expression {
    match expr.format() {
        Expression::UnOp {
            op: inner_op,
            expr: inner,
        } if matches!((&op.value, &inner_op.value), (UnOp::Minus, UnOp::Minus))
            && !op.has_comment()
            && !inner_op.has_comment() =>
        {
            *inner
        }
        expr => Expression::UnOp {
            op: op.format(),
            expr: Box::new(expr),
        },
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

/// a number in its base, grouped again
impl Formatting for Constant {
    fn format(self) -> Self {
        match self {
            Constant::Number(n) => Constant::Number(n.format().map(|n| {
                let suffix = n.suffix.map_or("", Integer::source_name);
                let digits = &n.text[..n.text.len() - suffix.len()];
                Number {
                    text: number(digits) + suffix,
                    ..n
                }
            })),
            Constant::Decimal(d) => Constant::Decimal(d.format()),
            Constant::Bool(b) => Constant::Bool(b.format()),
            Constant::Character(c) => Constant::Character(c.format()),
        }
    }
}

/// the comments before and after formatted
impl<T> Formatting for Token<T> {
    fn format(self) -> Self {
        self.map_trivia(Formatting::format)
    }
}

impl Formatting for Trivia {
    fn format(self) -> Self {
        match self {
            Trivia::Comment(comment) => Comment(text(comment.lines())).into(),
            Trivia::DocComment(doc) => {
                let (markdown, _): (_, Vec<_>) = doc.lower().into();
                DocComment::Markdown(documentation(markdown)).into()
            }
            Trivia::BlankLines => Trivia::BlankLines,
        }
    }
}

/// `doc` with each block of startlang (no tag, or `startlang`) formatted,
/// without its tag
fn documentation(doc: Documentation) -> Documentation {
    let blocks = doc.blocks().iter().cloned().map(|block| match block {
        Block::Code { lang, text } if lang.as_deref().is_none_or(|l| l == "startlang") => {
            Block::Code {
                lang: None,
                text: code(&text).unwrap_or(text),
            }
        }
        block => block,
    });
    Documentation::new(blocks.collect())
}

/// `text`, a sandbox, formatted; `None` if it has an error: kept as written
fn code(text: &str) -> Option<String> {
    let tokens = Result::from(text.lex(SourceId::Unknown, FileKind::Sandbox)).ok()?;
    let file = Result::from(tokens.parse()).ok()?;
    Some(format!("{}\n", Plain.string_of(&file.format()).trim_end()))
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
