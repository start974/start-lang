//! `pir`: the code as written, printed back with its comments; the span of
//! each node

use ir::builtin::{Integer, Unsigned};
use ir::location::{SourceId, Span, Spanned as _};
use ir::pir::definition::{EqDef, TypedBy};
use ir::pir::expression::Colon;
use ir::pir::expression::parenthesis::{LParen, Paren, RParen};
use ir::pir::file::EndOfInput;
use ir::pir::printer::{PLAIN, Printer as _};
use ir::pir::ty::BuiltinType;
use ir::pir::{
    Command, Definition, DefinitionName, Expression, ExpressionDefinition, ExpressionName,
    FileCode, FileSandbox, Literal, Main, MainDefinition, Pattern, Query, Type, TypeDefinition,
    TypeName,
};
use ir::token::{Comment, DocComment, Number, Token, Trivia};

/// `value` from `start` to `end`, without comment
fn tok<T>(value: T, start: u32, end: u32) -> Token<T> {
    Token::builder(value, Span::new(start, end)).build()
}

fn comment(text: &str) -> Trivia {
    Comment::from(text).into()
}

/// `text` from `start`, as the name of a definition, a use or a type
fn name<N>(text: &str, start: u32, role: fn(String) -> N) -> Token<N> {
    tok(role(text.to_string()), start, start + text.len() as u32)
}

/// `def a : u8 := (1_000 : T)`, documented
fn def_a() -> Command {
    let number = Number {
        value: 1000u32.into(),
        suffix: None,
        text: "1_000".to_string(),
    };
    let body = Expression::Paren(Paren {
        l_paren: tok(LParen, 15, 16),
        inner: Box::new(Expression::Typed {
            expr: Box::new(Expression::Literal(tok(Literal::from(number), 16, 21))),
            colon: tok(Colon, 22, 23),
            ty: Type::Variable(name("T", 24, TypeName)),
        }),
        r_paren: tok(RParen, 25, 26),
    });
    let keyword = Token::builder(ir::pir::definition::expression::Keyword, Span::new(0, 3))
        .item(DocComment::from(" a doc ").into())
        .build();
    Definition::Expression {
        keyword,
        definition: Box::new(ExpressionDefinition {
            pattern: name("a", 4, DefinitionName).into(),
            typed_by: Some(TypedBy {
                colon: tok(Colon, 6, 7),
                ty: Type::Builtin(tok(
                    BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
                    8,
                    11,
                )),
            }),
            eq_def: tok(EqDef, 12, 14),
            body,
        }),
    }
    .into()
}

/// `type T := bool`, after a comment
fn type_t() -> Command {
    let keyword = Token::builder(ir::pir::definition::ty::Keyword, Span::new(29, 33))
        .item(comment(" T "))
        .build();
    Definition::Type {
        keyword,
        definition: Box::new(TypeDefinition {
            name: name("T", 34, TypeName),
            eq_def: tok(EqDef, 36, 38),
            ty: Type::Builtin(tok(BuiltinType::Bool, 39, 43)),
        }),
    }
    .into()
}

/// `#eval 'c'` after a blank line, `#check true (* c *)`, `#help a`
fn others() -> [Command; 3] {
    let eval: Command = Query::Eval {
        keyword: Token::builder(ir::pir::query::eval::Keyword, Span::new(45, 50))
            .item(Trivia::BlankLines(1))
            .build(),
        expr: Box::new(Expression::Literal(tok(Literal::from('c'), 51, 54))),
    }
    .into();
    let check: Command = Query::Check {
        keyword: tok(ir::pir::query::check::Keyword, 56, 62),
        expr: Box::new(Expression::Literal(
            Token::builder(Literal::from(true), Span::new(63, 67))
                .trailing(vec![comment(" c ")])
                .build(),
        )),
    }
    .into();
    let help: Command = Query::Help {
        keyword: tok(ir::pir::query::help::Keyword, 78, 83),
        var: Box::new(name("a", 84, ExpressionName)),
    }
    .into();
    [eval, check, help]
}

/// the commands, then the end
fn file() -> FileSandbox {
    let mut commands = vec![def_a(), type_t()];
    commands.extend(others());
    FileSandbox {
        source: SourceId::Unknown,
        commands,
        end: Some(tok(EndOfInput, 87, 87)),
    }
}

#[test]
fn printed_back_with_its_comments() {
    assert_eq!(
        PLAIN.string_of(&file()),
        "(** a doc *)\n\
         def a : u8 := (1_000 : T)\n\
         (* T *)\n\
         type T := bool\n\
         \n\
         #eval 'c'\n\
         #check true (* c *)\n\
         #help a"
    );
}

#[test]
fn a_trailing_comment_after_its_token() {
    let var = Token::builder(DefinitionName("x".to_string()), Span::new(0, 1))
        .trailing(vec![comment(" c ")])
        .build();
    assert_eq!(PLAIN.string_of(&Pattern::Variable(var)), "x (* c *)");
}

#[test]
fn without_end_nothing_after_the_commands() {
    let file = FileSandbox {
        end: None,
        ..file()
    };
    assert!(PLAIN.string_of(&file).ends_with("#help a"));
}

#[test]
fn each_node_from_its_first_token_to_its_last() {
    let [eval, check, help] = others();
    let def = def_a();
    assert_eq!(def.span(), Span::new(0, 26));
    let Command::Definition(Definition::Expression {
        definition: expr_def,
        ..
    }) = &def
    else {
        unreachable!()
    };
    assert_eq!(expr_def.span(), Span::new(4, 26));
    assert_eq!(expr_def.body.span(), Span::new(15, 26));
    let ty = type_t();
    let Command::Definition(Definition::Type {
        definition: ty_def, ..
    }) = &ty
    else {
        unreachable!()
    };
    assert_eq!(
        (ty.span(), ty_def.span()),
        (Span::new(29, 43), Span::new(34, 43))
    );
    assert_eq!(eval.span(), Span::new(45, 54));
    assert_eq!(check.span(), Span::new(56, 67));
    assert_eq!(help.span(), Span::new(78, 85));
    let typed = Expression::Typed {
        expr: Box::new(Expression::Variable(name("x", 0, ExpressionName))),
        colon: tok(Colon, 2, 3),
        ty: Type::Variable(name("T", 4, TypeName)),
    };
    assert_eq!(typed.span(), Span::new(0, 5));
}

#[test]
fn the_comments_before_the_end_on_their_own_line() {
    let end = Token::builder(EndOfInput, Span::new(87, 87))
        .item(comment(" end "))
        .build();
    let file = FileSandbox {
        end: Some(end),
        ..file()
    };
    assert!(PLAIN.string_of(&file).ends_with("#help a\n(* end *)\n"));
    // alone in the file: nothing before them
    let alone = FileSandbox {
        commands: Vec::new(),
        ..file
    };
    assert_eq!(PLAIN.string_of(&alone), "(* end *)\n");
}

/// `(* m *) main : u8 := 3`, after `def a : u8 := 1` on its own line
fn code() -> FileCode {
    use ir::pir::file::code;
    let number = |n: u32, text: &str| Number {
        value: n.into(),
        suffix: None,
        text: text.to_string(),
    };
    let def = Definition::Expression {
        keyword: tok(ir::pir::definition::expression::Keyword, 0, 3),
        definition: Box::new(ExpressionDefinition {
            pattern: name("a", 4, DefinitionName).into(),
            typed_by: Some(TypedBy {
                colon: tok(Colon, 6, 7),
                ty: Type::Builtin(tok(
                    BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
                    8,
                    10,
                )),
            }),
            eq_def: tok(EqDef, 11, 13),
            body: Expression::Literal(tok(Literal::from(number(1, "1")), 14, 15)),
        }),
    };
    let main = Main {
        keyword: Token::builder(ir::pir::definition::main::Keyword, Span::new(25, 29))
            .item(comment(" m "))
            .build(),
        def: Box::new(MainDefinition {
            colon: tok(Colon, 30, 31),
            ty: tok(
                BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
                32,
                34,
            ),
            eq_def: tok(EqDef, 35, 37),
            body: Expression::Literal(tok(Literal::from(number(3, "3")), 38, 39)),
        }),
    };
    FileCode {
        source: SourceId::Unknown,
        commands: vec![code::Command::from(def), code::Command::from(main)],
        end: Some(tok(EndOfInput, 39, 39)),
    }
}

#[test]
fn a_file_of_code_printed_back_with_its_main() {
    assert_eq!(
        PLAIN.string_of(&code()),
        "def a : u8 := 1\n(* m *)\nmain : u8 := 3"
    );
}

#[test]
fn the_main_of_a_file_of_code_from_its_keyword_to_its_body() {
    let code = code();
    let main = &code.commands[1];
    assert_eq!(main.span(), Span::new(25, 39));
    let ir::pir::file::code::Command::Main(main_command) = main else {
        unreachable!()
    };
    assert_eq!(main_command.def.span(), Span::new(30, 39));
    // what comes before the keyword, as for the other commands
    assert_eq!(main.leading().len(), 1);
    assert_eq!(code.commands[0].leading().len(), 0);
    assert_eq!(code.commands[0].span(), Span::new(0, 15));
}

#[test]
fn a_file_of_code_without_command() {
    let empty = FileCode {
        commands: Vec::new(),
        ..code()
    };
    assert_eq!(PLAIN.string_of(&empty), "");
}
