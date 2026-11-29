//! `sir`: its documentation, its printing

use ir::builtin::Unsigned;
use ir::location::{SourceId, Span, Spanned as _};
use ir::sir::documentation::{Block, Documentation, Inline};
use ir::sir::printer::{Plain, Printer as _};
use ir::sir::ty::BuiltinType;
use ir::sir::{
    Command, Constant, Content, Definition, Expression, ExpressionDefinition, ExpressionKind, File,
    Node, Pattern, Type, TypeDefinition,
};
use ir::token::Token;
use num_bigint::BigInt;

#[test]
fn documentation_display() {
    let doc = Documentation::from(vec![
        "This is line 1.".to_string(),
        "This is line 2.".to_string(),
    ]);
    let expected = "This is line 1.\nThis is line 2.\n";
    assert_eq!(format!("{doc}"), expected);
}

#[test]
fn empty_by_default() {
    assert!(Documentation::default().is_empty());
    assert!(Documentation::from(Vec::new()).is_empty());
    assert!(!Documentation::from(vec!["a".to_string()]).is_empty());
}

#[test]
fn written_back_as_markdown() {
    let doc = Documentation::new(vec![
        Block::Paragraph(vec![
            Inline::Text("see ".into()),
            Inline::Code("a".into()),
            Inline::Text(", ".into()),
            Inline::Emphasis(vec![Inline::Text("very".into())]),
            Inline::Text(" ".into()),
            Inline::Strong(vec![Inline::Text("much".into())]),
            Inline::SoftBreak,
            Inline::Link {
                content: vec![Inline::Text("here".into())],
                url: "https://example.com".into(),
            },
        ]),
        Block::Code {
            lang: Some("startlang".into()),
            text: "#eval a\n".into(),
        },
        Block::Raw("- a list".into()),
    ]);
    assert_eq!(
        doc.lines(),
        [
            "see `a`, *very* **much**",
            "[here](https://example.com)",
            "",
            "```startlang",
            "#eval a",
            "```",
            "",
            "- a list",
        ]
    );
}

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
    let one = Expression {
        kind: ExpressionKind::Constant(node(Constant::from(BigInt::from(1u8)), 16, 17)),
        span: Span::new(16, 17),
    };
    let body = Expression {
        kind: ExpressionKind::Typed {
            expr: Box::new(one),
            ty: Type::Variable(node("T".into(), 20, 21)),
        },
        span: Span::new(15, 22),
    };
    Definition::Expression(Box::new(ExpressionDefinition {
        doc: doc("a"),
        pattern: Pattern::Variable(node("a".into(), 4, 5)),
        ty: Some(Type::Builtin(node(
            BuiltinType::Unsigned(Unsigned::U8),
            8,
            11,
        ))),
        body,
    }))
}

/// `type T := bool`
fn type_t() -> Definition {
    Definition::Type(Box::new(TypeDefinition {
        doc: None,
        name: node("T".into(), 5, 6),
        ty: Type::Builtin(node(BuiltinType::Bool, 10, 14)),
    }))
}

fn constant(c: Node<Constant>, span: Span) -> Expression {
    Expression {
        kind: ExpressionKind::Constant(c),
        span,
    }
}

#[test]
fn a_sandbox_printed_its_commands_in_order() {
    let file = File {
        source: SourceId::Unknown,
        module_doc: doc("m"),
        content: Content::Sandbox(vec![
            Command::Definition(def_a()),
            Command::Definition(type_t()),
            Command::Eval(constant(
                node(Constant::Character('c'), 0, 3),
                Span::new(0, 3),
            )),
            Command::TypeOf(constant(node(Constant::Bool(true), 0, 4), Span::new(0, 4))),
            Command::Help(node("a".into(), 0, 1)),
        ]),
    };
    assert_eq!(
        Plain.string_of(&file),
        "(** m *)\n\n(** a *)\ndef a : u8 := (1 : T)\ntype T := bool\neval 'c'\ntypeof true\nhelp a"
    );
}

#[test]
fn a_code_file_printed_its_definitions() {
    let untyped = Definition::Expression(Box::new(ExpressionDefinition {
        doc: None,
        pattern: Pattern::Variable(node("b".into(), 4, 5)),
        ty: None,
        body: Expression {
            kind: ExpressionKind::Variable(node("a".into(), 9, 10)),
            span: Span::new(9, 10),
        },
    }));
    let file = File {
        source: SourceId::Unknown,
        module_doc: None,
        content: Content::Code(vec![type_t(), untyped]),
    };
    assert_eq!(Plain.string_of(&file), "type T := bool\ndef b := a");
}

#[test]
fn a_node_from_a_token_its_value_and_span() {
    let token = Token::builder('x', Span::new(2, 3)).build();
    let from = Node::from(&token);
    assert_eq!((from.value, from.span()), ('x', Span::new(2, 3)));
    let e = constant(node(Constant::Bool(false), 7, 12), Span::new(7, 11));
    assert_eq!(e.span(), Span::new(7, 11));
}

#[test]
fn its_blocks_in_order() {
    let blocks = vec![
        Block::Raw("# t".into()),
        Block::Paragraph(vec![Inline::HardBreak]),
    ];
    let doc = Documentation::new(blocks.clone());
    assert_eq!(doc.blocks(), blocks);
    assert_eq!(doc.to_string(), "# t\n\n\\\n\n");
}
