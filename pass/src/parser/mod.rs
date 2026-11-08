//! Tokens → `pir::File`: the whole token stream at once.

mod builder;
pub use builder::Builder;
mod error;
mod parsing;

use crate::checked::{check_debug, unless};
use crate::{Checked, CheckedResult, Pass};
use errors::Errors;
use ir::location::{SourceId, Spanned};
use ir::pir;
use ir::token::{Token, TokenKind, TokenStream};

use parsing::file;

type ErrorChumsky<'tokens> = chumsky::error::Rich<'tokens, Token<TokenKind>>;

/// parser of the token stream of one source
#[derive(Debug, Default, Clone)]
pub struct Parser {
    /// source of the tokens, kept in the `pir::File`
    source: SourceId,
    /// print the `pir`
    debug: bool,
}

impl Pass for Parser {
    type Builder = Builder;
    type Input<'i> = Checked<TokenStream>;
    type Output<'o> = pir::File;

    /// parse the whole token stream: the commands it could read, and every
    /// parsing error
    // both variants hold the whole file: boxing the error saves nothing
    #[allow(clippy::result_large_err)]
    fn run(&mut self, tokens: &Checked<TokenStream>) -> CheckedResult<pir::File> {
        let (file, errors) = self.parse(tokens);
        check_debug(unless(file, errors), self.debug)
    }
}

impl Parser {
    /// the commands of `tokens` it could read, the broken ones skipped, and
    /// every parsing error
    fn parse(&self, tokens: &TokenStream) -> (pir::File, Errors) {
        use chumsky::prelude::*;

        let last = tokens.last_span();
        let eoi = SimpleSpan::from(last.start()..last.end());
        let tokens = tokens
            .iter()
            .map(|token| {
                let span = token.span();
                (token.clone(), SimpleSpan::from(span.start()..span.end()))
            })
            .collect::<Vec<_>>();
        let input = tokens.map(eoi, |(token, span)| (token, span));

        let (file, errs) = file().parse(input).into_output_errors();
        let file = pir::File {
            source: self.source.clone(),
            ..file.unwrap_or_default()
        };
        (file, errs.iter().map(error::error_parsing).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Builder as _;
    use crate::lexer::Lexer;
    use pp::MessageTheme;

    /// the commands of `text` parsed, and every parsing error
    struct Parsed {
        value: pir::File,
        errors: Errors,
    }

    impl Parsed {
        fn is_ok(&self) -> bool {
            self.errors.is_empty()
        }
    }

    fn parse(text: &str) -> Parsed {
        let tokens = Lexer::builder()
            .build()
            .run(text)
            .unwrap_or_else(|_| panic!("lexing error in {text}"));
        let (value, errors) = Parser::builder().build().parse(&tokens);
        Parsed { value, errors }
    }

    #[test]
    fn whole_file() {
        let parsed = parse("Def a := 1.\nEval a.\n$ (a : nat).");
        assert!(parsed.is_ok());
        assert_eq!(parsed.value.commands.len(), 3);
    }

    #[test]
    fn empty_file() {
        let parsed = parse("  (* nothing *)  ");
        assert!(parsed.is_ok());
        assert!(parsed.value.commands.is_empty());
    }

    #[test]
    fn every_broken_command_is_reported() {
        // `d.` and `Def := 2.` are broken; parsing goes on after each one and
        // keeps the three valid commands
        let parsed = parse("Eval 1.\nd.\nEval 2.\nDef := 2.\nEval 3.");
        assert_eq!(parsed.errors.len(), 2);
        assert_eq!(parsed.value.commands.len(), 3);
        for err in &parsed.errors {
            let recovery = err
                .recovery()
                .map(|msg| msg.make_string(&MessageTheme::default()));
            assert_eq!(
                recovery.as_deref(),
                Some("the command is skipped up to the next \".\"")
            );
        }
    }

    #[test]
    fn broken_command_up_to_the_end() {
        let parsed = parse("Eval 1.\nEval (2");
        assert_eq!(parsed.errors.len(), 1);
        assert_eq!(parsed.value.commands.len(), 1);
    }

    /// the text, expected and found of the only error of `text`
    fn only_error(text: &str) -> [Option<String>; 3] {
        let parsed = parse(text);
        assert_eq!(parsed.errors.len(), 1, "{text}");
        let err = parsed.errors.into_iter().next().unwrap();
        let theme = MessageTheme::default();
        [err.text(), err.expected(), err.found()].map(|msg| msg.map(|msg| msg.make_string(&theme)))
    }

    #[test]
    fn error_says_what_is_wrong_and_notes_expected_and_found() {
        assert_eq!(
            only_error("Eval 1 2."),
            [
                Some("unexpected token.".into()),
                Some("\":\", \".\"".into()),
                Some("NUMBER \"2\"".into()),
            ]
        );
        assert_eq!(
            only_error("Eval 1"),
            [
                Some("unexpected end of input.".into()),
                Some("\":\", \".\"".into()),
                Some("EOI".into()),
            ]
        );
    }

    /// the commands of `text`, which has no error
    fn commands(text: &str) -> Vec<pir::CommandKind> {
        let parsed = parse(text);
        assert!(parsed.is_ok(), "errors in {text}");
        parsed
            .value
            .commands
            .into_iter()
            .map(|cmd| cmd.kind)
            .collect()
    }

    /// the expression of the only command of `text`, an `Eval`
    fn eval(text: &str) -> pir::Expression {
        match commands(text).pop() {
            Some(pir::CommandKind::Eval { expr, .. }) => expr,
            kind => panic!("not an Eval: {kind:?}"),
        }
    }

    #[test]
    fn every_command_with_each_keyword() {
        use pir::CommandKind;
        let keywords: Vec<_> = commands(
            "Def a := 1. Definition b := 2. Type T := nat. Ty U := T.
             Eval a. $ a. TypeOf a. ?: a. Help a. ? a.",
        )
        .into_iter()
        .map(|kind| match kind {
            CommandKind::ExpressionDefinition { keyword, .. } => format!("{:?}", keyword.value),
            CommandKind::TypeDefinition { keyword, .. } => format!("{:?}", keyword.value),
            CommandKind::Eval { keyword, .. } => format!("{:?}", keyword.value),
            CommandKind::TypeOf { keyword, .. } => format!("{:?}", keyword.value),
            CommandKind::Help { keyword, var } => format!("{:?} {}", keyword.value, var.value),
        })
        .collect();
        assert_eq!(
            keywords,
            [
                "Def",
                "Definition",
                "Type",
                "Ty",
                "Eval",
                "EvalOp",
                "TypeOf",
                "TypeOfOp",
                "Help a",
                "HelpOp a"
            ]
        );
    }

    #[test]
    fn constants() {
        use pir::{Constant, Expression};
        assert!(matches!(eval("Eval true."), Expression::Constant(Constant::Bool(b)) if b.value));
        assert!(matches!(
            eval("Eval 42."),
            Expression::Constant(Constant::Number(_))
        ));
        assert!(
            matches!(eval("Eval 'c'."), Expression::Constant(Constant::Character(c)) if c.value == 'c')
        );
        assert!(matches!(eval("Eval x."), Expression::Variable(x) if x.value == "x"));
    }

    #[test]
    fn typed_expression_in_parentheses() {
        use pir::{Expression, Type};
        let Expression::Paren(paren) = eval("Eval (1 : nat).") else {
            panic!("not in parentheses")
        };
        let Expression::Typed { expr, ty, .. } = *paren.inner else {
            panic!("not typed")
        };
        assert!(matches!(*expr, Expression::Constant(_)));
        assert!(matches!(ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Nat));

        let Expression::Typed { ty, .. } = eval("Eval x : T.") else {
            panic!("not typed")
        };
        assert!(matches!(ty, Type::Variable(t) if t.value == "T"));
    }

    #[test]
    fn definitions_with_their_types() {
        use pir::{CommandKind, Type};
        let mut kinds = commands("Def a : bool := true. Type T := char.").into_iter();
        let Some(CommandKind::ExpressionDefinition { def, .. }) = kinds.next() else {
            panic!("not an expression definition")
        };
        let typed_by = def.typed_by.expect("typed");
        assert!(matches!(typed_by.ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Bool));
        let Some(CommandKind::TypeDefinition { def, .. }) = kinds.next() else {
            panic!("not a type definition")
        };
        assert_eq!(def.name.value, "T");
        assert!(matches!(def.ty, Type::Builtin(b) if b.value == pir::ty::BuiltinType::Char));
    }
}
