//! `Graph`: a vertex per definition, the target of each use, the order

use diagnostic::Diagnostic;
use diagnostic::Partial;
use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
use ir::kir::{ExprStore as _, TypeStore as _};
use ir::location::Span;
use ir::location::{FileKind, SourceId, Spanned as _};
use ir::{kir, sir};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{Env, Graph, Target};

/// `src`, a file of `kind`, lexed, parsed and lowered
fn file(src: &str, kind: FileKind) -> sir::File {
    src.lex(SourceId::File("m.snbx".into()), kind)
        .into_result()
        .ok()
        .and_then(|tokens| tokens.parse().into_result().ok())
        .and_then(|pir| pir.lower().into_result().ok())
        .unwrap_or_else(|| panic!("lexing or parsing error in {src}"))
}

/// the edges of each vertex of `graph`, by name
fn edges<'a>(graph: &Graph<'a>) -> Vec<(&'a str, Vec<&'a str>)> {
    let name = |v: usize| graph.vertices()[v].def.name().value.as_str();
    (0..graph.vertices().len())
        .map(|v| (name(v), graph.edges(v).iter().map(|&to| name(to)).collect()))
        .collect()
}

/// the codes of the errors of `graph`
fn codes<T, E>(graph: &Partial<T, E>) -> Vec<i32>
where
    E: Diagnostic,
{
    graph.errors.iter().map(Diagnostic::code).collect()
}

/// the target of the use at `start..end`
fn target(graph: &Graph<'_>, start: u32, end: u32) -> Option<Target> {
    graph.target(Span::new(start, end))
}

#[test]
fn forward_a_use_before_its_definition() {
    let sir = file(
        "def a : T := b.\ndef b := 1.\ntype T := nat.\ndef c := a.",
        FileKind::Code,
    );
    let graph = Graph::new(&sir, &Env::default());
    assert_eq!(codes(&graph), []);
    let graph = graph.value;
    assert_eq!(
        edges(&graph),
        [
            ("a", vec!["T", "b"]),
            ("b", vec![]),
            ("T", vec![]),
            ("c", vec!["a"])
        ]
    );
    // `b` in `a`, `a` in `c`
    assert_eq!(target(&graph, 13, 14), Some(Target::Vertex(1)));
    assert_eq!(target(&graph, 52, 53), Some(Target::Vertex(0)));
    assert_eq!(graph.vertices()[2].command, 2);
}

#[test]
fn forward_a_cycle_and_itself() {
    let sir = file(
        "def a := b.\ndef b := a.\ndef c := (c : nat).",
        FileKind::Code,
    );
    let graph = Graph::new(&sir, &Env::default()).value;
    assert_eq!(
        edges(&graph),
        [("a", vec!["b"]), ("b", vec!["a"]), ("c", vec!["c"])]
    );
}

/// the names of the vertices of `src` in order, with the error codes
fn order(src: &str, kind: FileKind) -> (Vec<String>, Vec<i32>) {
    let sir = file(src, kind);
    let graph = Graph::new(&sir, &Env::default()).value;
    let order = graph.order();
    let names = (order.value.iter())
        .map(|&v| graph.vertices()[v].def.name().value.clone())
        .collect();
    (names, codes(&order))
}

#[test]
fn order_after_the_uses_else_in_source_order() {
    let (names, codes) = order(
        "def a : T := b.\ndef c := 1.\ndef b := 1.\ntype T := nat.",
        FileKind::Code,
    );
    assert_eq!((names, codes), (strings(&["T", "b", "a", "c"]), vec![]));
    // in `Sandbox`, the source order
    let (names, _) = order("def a := 1.\ndef a := a.\ndef b := a.", FileKind::Sandbox);
    assert_eq!(names, strings(&["a", "a", "b"]));
}

#[test]
fn a_cycle_in_source_order_with_its_error() {
    assert_eq!(order("def a := b.\ndef b := a.", FileKind::Code).1, [505]);
    let types = "def a : T := 1.\ntype T := U.\ntype U := T.";
    assert_eq!(order(types, FileKind::Code).1, [505]);
    let (names, codes) = order("def a := (a : nat).", FileKind::Code);
    assert_eq!((names, codes), (strings(&["a"]), vec![505]));
    // the cycle `a → b → a`, reported on `a`, not on `c`
    let sir = file("def c := a.\ndef a := b.\ndef b := a.", FileKind::Code);
    let order = Graph::new(&sir, &Env::default()).value.order();
    assert_eq!(order.value, [0, 1, 2]);
    let error = order.errors.into_iter().next().expect("the cycle");
    assert_eq!(error.span(), Span::new(16, 17));
    let text = Plain::default().message(&error.text(), Part::Text);
    assert!(text.contains("each one uses the next"), "{text}");
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

#[test]
fn forward_a_name_defined_once() {
    // the second `a` is not a vertex: every use is of the first one
    let sir = file("def a := 1.\ndef a := 2.\ndef c := a.", FileKind::Code);
    let graph = Graph::new(&sir, &Env::default());
    assert_eq!(codes(&graph), [504]);
    assert_eq!(edges(&graph.value), [("a", vec![]), ("c", vec!["a"])]);
    assert_eq!(target(&graph.value, 33, 34), Some(Target::Vertex(0)));
    // whatever its kind
    let sir = file("def a := 1.\ntype a := nat.", FileKind::Code);
    assert_eq!(codes(&Graph::new(&sir, &Env::default())), [504]);
}

#[test]
fn shadowed_the_last_definition_before() {
    // the second `a` uses the first; `b` the second
    let sir = file("def a := 1.\ndef a := a.\ndef b := a.", FileKind::Sandbox);
    let graph = Graph::new(&sir, &Env::default());
    assert_eq!(codes(&graph), []);
    assert_eq!(
        edges(&graph.value),
        [("a", vec![]), ("a", vec!["a"]), ("b", vec!["a"])]
    );
    assert_eq!(target(&graph.value, 21, 22), Some(Target::Vertex(0)));
    assert_eq!(target(&graph.value, 33, 34), Some(Target::Vertex(1)));
    // a use before the definition: not found
    let sir = file("def a := b.\ndef b := 1.", FileKind::Sandbox);
    assert_eq!(codes(&Graph::new(&sir, &Env::default())), [501]);
}

#[test]
fn a_previous_module_shadowed_by_the_file() {
    let mut previous = kir::Module::new(kir::ModuleId(0), SourceId::Tui(1));
    let name = |value: &str| sir::Node {
        value: value.to_string(),
        span: Span::default(),
    };
    let p = previous.declare_expr(name("p"));
    previous.define_expr(p, kir::Expression::error(Span::default()));
    let t = previous.declare_type(name("a"));
    previous.define_type(t, kir::Type::error(Span::default()));
    previous.command(kir::Command::define_expr(&previous, p));
    previous.command(kir::Command::define_type(&previous, t));
    previous.define();
    let mut env = Env::default();
    env.keep(previous);
    // `p` of the previous module, no edge; `a` of the file in `Code`
    let src = "def c := a.\ndef b := p.\ndef a := 1.";
    let sir = file(src, FileKind::Code);
    let graph = Graph::new(&sir, &env);
    assert_eq!(codes(&graph), []);
    assert_eq!(
        edges(&graph.value),
        [("c", vec!["a"]), ("b", vec![]), ("a", vec![])]
    );
    let p = kir::DefId::Expr(p);
    assert_eq!(target(&graph.value, 21, 22), Some(Target::Previous(p)));
    // the type `a` of the previous module in `Sandbox`: a wrong kind
    let sir = file(src, FileKind::Sandbox);
    let graph = Graph::new(&sir, &env);
    assert_eq!(codes(&graph), [503]);
    assert_eq!(target(&graph.value, 9, 10), None);
}

#[test]
fn errors_of_the_names() {
    let sir = file(
        "type T := nat.\ndef a : a := T.\ndef b := x.",
        FileKind::Code,
    );
    let graph = Graph::new(&sir, &Env::default());
    assert_eq!(codes(&graph), [503, 503, 501]);
    // a help of either kind
    let sir = file("type T := nat.\n#help y.\n#help T.", FileKind::Sandbox);
    let graph = Graph::new(&sir, &Env::default());
    assert_eq!(codes(&graph), [501]);
    assert_eq!(target(&graph.value, 30, 31), Some(Target::Vertex(0)));
}
