//! `pir`: the code as written, printed back with its comments; the span of
//! each node

use ir::location::{FileKind, SourceId, Span, Spanned as _};
use ir::pir::command::{self, CommandKind};
use ir::pir::expression::definition::TypedBy;
use ir::pir::expression::parenthesis::Paren;
use ir::pir::file::EndOfInput;
use ir::pir::operator::{Colon, Dot, EqDef, LParen, RParen};
use ir::pir::printer::{Plain, Printer as _};
use ir::pir::ty::BuiltinType;
use ir::pir::{Command, Expression, ExpressionDefinition, File, Pattern, Type, TypeDefinition};
use ir::token::{Comment, DocComment, Number, Token, Trivia};

/// `value` from `start` to `end`, without comment
fn tok<T>(value: T, start: u32, end: u32) -> Token<T> {
    Token::builder(value, Span::new(start, end)).build()
}

fn comment(text: &str) -> Trivia {
    Comment::from(text).into()
}

fn name(text: &str, start: u32) -> Token<String> {
    tok(text.to_string(), start, start + text.len() as u32)
}

/// `def a : nat := (1_000 : T).`, documented
fn def_a() -> Command {
    let number = Number {
        value: 1000u32.into(),
        text: "1_000".to_string(),
    };
    let body = Expression::Paren(Paren {
        l_paren: tok(LParen, 15, 16),
        inner: Box::new(Expression::Typed {
            expr: Box::new(Expression::Constant(tok(number, 16, 21).into())),
            colon: tok(Colon, 22, 23),
            ty: Type::Variable(name("T", 24)),
        }),
        r_paren: tok(RParen, 25, 26),
    });
    let keyword = Token::builder(command::Definition, Span::new(0, 3))
        .item(DocComment::from(" a doc ").into())
        .build();
    Command {
        kind: CommandKind::ExpressionDefinition {
            keyword,
            def: Box::new(ExpressionDefinition {
                pattern: name("a", 4).into(),
                typed_by: Some(TypedBy {
                    colon: tok(Colon, 6, 7),
                    ty: Type::Builtin(tok(BuiltinType::Nat, 8, 11)),
                }),
                eq_def: tok(EqDef, 12, 14),
                body,
            }),
        },
        dot: tok(Dot, 26, 27),
    }
}

/// `type T := bool.`, after a comment
fn type_t() -> Command {
    let keyword = Token::builder(command::Type, Span::new(29, 33))
        .item(comment(" T "))
        .build();
    Command {
        kind: CommandKind::TypeDefinition {
            keyword,
            def: Box::new(TypeDefinition {
                name: name("T", 34),
                eq_def: tok(EqDef, 36, 38),
                ty: Type::Builtin(tok(BuiltinType::Bool, 39, 43)),
            }),
        },
        dot: tok(Dot, 43, 44),
    }
}

/// `#eval 'c'.` after a blank line, `#check true (* c *) .`, `#help a.`
fn others() -> [Command; 3] {
    let eval = Command {
        kind: CommandKind::Eval {
            keyword: Token::builder(command::Eval, Span::new(45, 50))
                .item(Trivia::BlankLines)
                .build(),
            expr: Box::new(Expression::Constant(tok('c', 51, 54).into())),
        },
        dot: tok(Dot, 54, 55),
    };
    let check = Command {
        kind: CommandKind::TypeOf {
            keyword: tok(command::Check, 56, 62),
            expr: Box::new(Expression::Constant(tok(true, 63, 67).into())),
        },
        dot: Token::builder(Dot, Span::new(76, 77))
            .item(comment(" c "))
            .build(),
    };
    let help = Command {
        kind: CommandKind::Help {
            keyword: tok(command::Help, 78, 83),
            var: Box::new(name("a", 84)),
        },
        dot: tok(Dot, 85, 86),
    };
    [eval, check, help]
}

/// the commands, then the end
fn file() -> File {
    let mut commands = vec![def_a(), type_t()];
    commands.extend(others());
    File {
        source: SourceId::Unknown,
        kind: FileKind::Sandbox,
        commands,
        end: Some(tok(EndOfInput, 87, 87)),
    }
}

#[test]
fn printed_back_with_its_comments() {
    assert_eq!(
        Plain.string_of(&file()),
        "(** a doc *)\n\
         def a : nat := (1_000 : T).\n\
         (* T *) type T := bool.\n\
         \n\
         #eval 'c'.\n\
         #check true (* c *).\n\
         #help a."
    );
}

#[test]
fn a_trailing_comment_after_its_token() {
    let var = Token::builder("x".to_string(), Span::new(0, 1))
        .trailing(vec![comment(" c ")])
        .build();
    assert_eq!(Plain.string_of(&Pattern::Variable(var)), "x (* c *)");
}

#[test]
fn without_end_nothing_after_the_commands() {
    let file = File {
        end: None,
        ..file()
    };
    assert!(Plain.string_of(&file).ends_with("#help a."));
}

#[test]
fn each_node_from_its_first_token_to_its_last() {
    let [eval, check, help] = others();
    let def = def_a();
    assert_eq!(def.span(), Span::new(0, 27));
    let CommandKind::ExpressionDefinition { def: expr_def, .. } = &def.kind else {
        unreachable!()
    };
    assert_eq!(expr_def.span(), Span::new(4, 26));
    assert_eq!(expr_def.body.span(), Span::new(15, 26));
    let ty = type_t();
    let CommandKind::TypeDefinition { def: ty_def, .. } = &ty.kind else {
        unreachable!()
    };
    assert_eq!(
        (ty.span(), ty_def.span()),
        (Span::new(29, 44), Span::new(34, 43))
    );
    assert_eq!(eval.span(), Span::new(45, 55));
    assert_eq!(check.span(), Span::new(56, 77));
    assert_eq!(help.span(), Span::new(78, 86));
    let typed = Expression::Typed {
        expr: Box::new(Expression::Variable(name("x", 0))),
        colon: tok(Colon, 2, 3),
        ty: Type::Variable(name("T", 4)),
    };
    assert_eq!(typed.span(), Span::new(0, 5));
}

#[test]
fn the_comments_before_the_end_on_their_own_line() {
    let end = Token::builder(EndOfInput, Span::new(87, 87))
        .item(comment(" end "))
        .build();
    let file = File {
        end: Some(end),
        ..file()
    };
    assert!(Plain.string_of(&file).ends_with("#help a.\n(* end *)\n"));
    // alone in the file: nothing before them
    let alone = File {
        commands: Vec::new(),
        ..file
    };
    assert_eq!(Plain.string_of(&alone), "(* end *)\n");
}
