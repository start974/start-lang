//! The implementation of `Formatting`, node by node.

use super::Formatting;
use ir::pir::expression::parenthesis::Paren;
use ir::pir::{self, Command, CommandKind, Constant, Expression};
use ir::token::Number;

impl Formatting for pir::File {
    fn format(self) -> Self {
        pir::File {
            commands: self.commands.into_iter().map(Formatting::format).collect(),
            ..self
        }
    }
}

/// the expression of a command formatted
impl Formatting for Command {
    fn format(self) -> Self {
        let kind = match self.kind {
            CommandKind::ExpressionDefinition { keyword, def } => {
                CommandKind::ExpressionDefinition {
                    keyword,
                    def: Box::new(pir::ExpressionDefinition {
                        body: def.body.format(),
                        ..*def
                    }),
                }
            }
            CommandKind::Eval { keyword, expr } => CommandKind::Eval {
                keyword,
                expr: expr.format(),
            },
            CommandKind::TypeOf { keyword, expr } => CommandKind::TypeOf {
                keyword,
                expr: expr.format(),
            },
            kind @ (CommandKind::TypeDefinition { .. } | CommandKind::Help { .. }) => kind,
        };
        Command { kind, ..self }
    }
}

/// the useless parentheses removed, inside out
impl Formatting for Expression {
    fn format(self) -> Self {
        match self {
            Expression::Paren(paren) => parenthesized(paren, false),
            Expression::Typed { expr, colon, ty } => Expression::Typed {
                // a typed expression keeps its parentheses here: `(e : A) : B`
                expr: Box::new(match *expr {
                    Expression::Paren(paren) => parenthesized(paren, true),
                    expr => expr.format(),
                }),
                colon,
                ty,
            },
            Expression::Constant(Constant::Number(n)) => {
                Expression::Constant(Constant::Number(n.map(|n| Number {
                    text: number(&n.text),
                    ..n
                })))
            }
            expr @ (Expression::Variable(_) | Expression::Constant(_)) => expr,
        }
    }
}

/// `paren` with its content formatted, kept if a comment is written before one
/// of them or if `typed_kept` and its content is a typed expression; its
/// content alone otherwise
fn parenthesized(mut paren: Paren<Box<Expression>>, typed_kept: bool) -> Expression {
    paren.inner = Box::new(paren.inner.format());
    let needed = typed_kept && matches!(*paren.inner, Expression::Typed { .. });
    if needed || paren.l_paren.has_comment() || paren.r_paren.has_comment() {
        Expression::Paren(paren)
    } else {
        *paren.inner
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
