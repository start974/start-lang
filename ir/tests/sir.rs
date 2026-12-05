//! `sir`: its printing

use ir::builtin::{Integer, Unsigned};
use ir::documentation::Documentation;
use ir::location::{SourceId, Span, Spanned as _};
use ir::sir::definition;
use ir::sir::printer::{PLAIN, Printer as _};
use ir::sir::ty::BuiltinType;
use ir::sir::{
    Code, Command, Content, Definition, Expression, File, Literal, Node, Pattern, Query, Sandbox,
    Type,
};
use ir::token::Token;
use num_bigint::BigUint;

fn node<T>(value: T, start: u32, end: u32) -> Node<T> {
    Node {
        value,
        span: Span::new(start, end),
    }
}

fn doc(line: &str) -> Option<Documentation> {
    Some(vec![line.to_string()].into())
}

/// `def a : u8 := (1 : T)`, documented
fn def_a() -> Definition {
    let one = Expression::Literal(node(Literal::from(BigUint::from(1u8)), 16, 17));
    let body = Expression::Typed {
        expr: Box::new(one),
        ty: Type::Variable(node("T".into(), 20, 21)),
    };
    Definition::Expression(Box::new(definition::Expression {
        doc: doc("a"),
        pattern: Pattern::Variable(node("a".into(), 4, 5)),
        ty: Some(Type::Builtin(node(
            BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
            8,
            11,
        ))),
        body,
    }))
}

/// `type T := bool`
fn type_t() -> Definition {
    Definition::Type(Box::new(definition::Type {
        doc: None,
        name: node("T".into(), 5, 6),
        ty: Type::Builtin(node(BuiltinType::Bool, 10, 14)),
    }))
}

fn literal(c: Node<Literal>) -> Expression {
    Expression::Literal(c)
}

#[test]
fn a_sandbox_printed_its_commands_in_order() {
    let file = File {
        source: SourceId::Unknown,
        module_doc: doc("m"),
        content: Content::Sandbox(Sandbox {
            commands: vec![
                Command::Definition(def_a()),
                Command::Definition(type_t()),
                Query::Eval(literal(node(Literal::Character('c'), 0, 3))).into(),
                Query::TypeOf(literal(node(Literal::Bool(true), 0, 4))).into(),
                Query::Help(node("a".into(), 0, 1)).into(),
            ],
        }),
    };
    assert_eq!(
        PLAIN.string_of(&file),
        "(** m *)\n\n(** a *)\ndef a : u8 := (1 : T)\ntype T := bool\neval 'c'\ntypeof true\nhelp a"
    );
}

#[test]
fn a_code_file_printed_its_definitions() {
    let untyped = Definition::Expression(Box::new(definition::Expression {
        doc: None,
        pattern: Pattern::Variable(node("b".into(), 4, 5)),
        ty: None,
        body: Expression::Variable(node("a".into(), 9, 10)),
    }));
    let file = File {
        source: SourceId::Unknown,
        module_doc: None,
        content: Content::Code(Code {
            definitions: vec![type_t(), untyped],
            main: None,
        }),
    };
    assert_eq!(PLAIN.string_of(&file), "type T := bool\ndef b := a");
}

#[test]
fn a_main_printed_with_its_type() {
    let main = definition::Main {
        doc: doc("e"),
        span: Span::new(0, 4),
        ty: Type::Builtin(node(
            BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
            7,
            9,
        )),
        body: literal(node(Literal::Bool(true), 12, 16)),
    };
    let file = File {
        source: SourceId::Unknown,
        module_doc: None,
        content: Content::Code(Code {
            definitions: vec![type_t()],
            main: Some(main),
        }),
    };
    assert_eq!(
        PLAIN.string_of(&file),
        "type T := bool\n(** e *)\nmain : u8 := true"
    );
}

#[test]
fn a_node_from_a_token_its_value_and_span() {
    let token = Token::builder('x', Span::new(2, 3)).build();
    let from = Node::from(&token);
    assert_eq!((from.value, from.span()), ('x', Span::new(2, 3)));
    let e = literal(node(Literal::Bool(false), 7, 12));
    assert_eq!(e.span(), Span::new(7, 12));
}

#[test]
fn a_decimal_is_its_value_and_its_suffix_not_its_text() {
    use ir::builtin::Float;
    use ir::sir::Decimal;
    use ir::token::Decimal as Written;
    let literal = Literal::from(Written {
        value: "0.0105".parse().unwrap(),
        suffix: Some(Float::F32),
        text: "1_0.5e-3f32".into(),
    });
    assert_eq!(
        literal,
        Literal::Decimal(Decimal {
            value: "0.0105".parse().unwrap(),
            suffix: Some(Float::F32)
        })
    );
    assert_eq!(PLAIN.string_of(&literal), "0.0105f32");
    // a whole value keeps a point
    let whole = Literal::Decimal(Decimal {
        value: "1000".parse().unwrap(),
        suffix: None,
    });
    assert_eq!(PLAIN.string_of(&whole), "1000.0");
}
