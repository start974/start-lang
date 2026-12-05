//! The formatting of a token: its comments and blank lines, then its value.

use super::documentation::documentation;
use crate::formatting::Formatting;
use crate::lowering::Lowering as _;
use ir::builtin::Type as BuiltinType;
use ir::pir::definition::EqDef;
use ir::pir::expression::Colon;
use ir::pir::expression::parenthesis::{LParen, RParen};
use ir::pir::file::EndOfInput;
use ir::pir::{self, DefinitionName, ExpressionName, TypeName};
use ir::token::{Comment, DocComment, Token, Trivia};

// ============================================================================
// Token
// ============================================================================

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
pub(super) fn command_keyword<T>(token: Token<T>) -> Token<T>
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
    pir::definition::expression::Keyword,
    pir::definition::ty::Keyword,
    pir::definition::main::Keyword,
    pir::query::eval::Keyword,
    pir::query::check::Keyword,
    pir::query::help::Keyword,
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

// ============================================================================
// Trivia
// ============================================================================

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

// ============================================================================
// Comment
// ============================================================================

/// the text of a comment made of `lines`: one space after the opening and
/// before the closing; nothing for no line
fn text(lines: Vec<String>) -> String {
    if lines.is_empty() {
        String::new()
    } else {
        format!(" {} ", lines.join("\n"))
    }
}
