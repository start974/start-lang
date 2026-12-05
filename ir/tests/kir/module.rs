//! `Module`: its definitions, its commands, its dependencies

use crate::AnyScope;
use ir::builtin::Type as BuiltinType;
use ir::kir::{
    Command, CommandKind, DefId, Documentation, Documented as _, DocumentedStore as _, ExprDef,
    ExprId, ExprStore as _, Expression, Literal, Module, ModuleId, Named as _, NamedStore as _,
    Node, Scope as _, Type, TypeId, TypeStore as _,
};
use ir::location::{SourceId, Span};
use ir::printer::DocBuilder;
use ir::printer::{Annotation, Printer, Special};

fn node<T>(value: T) -> Node<T> {
    Node {
        value,
        span: Span::default(),
    }
}

fn module(id: usize) -> Module {
    Module::new(ModuleId(id), SourceId::File("m".into()))
}

/// the type `name`, defined by an error
fn error_type(module: &mut Module, name: &str) -> TypeId {
    let id = module.declare_type(node(name.to_string()));
    module.define_type(id, Type::error(Span::default()));
    id
}

/// the expression `name`, declared
fn expr(module: &mut Module, name: &str) -> ExprId {
    module.declare_expr(node(name.to_string()))
}

fn var(id: ExprId) -> Expression {
    Expression::variable(&AnyScope, node(id))
}

fn ty_var(id: TypeId) -> Type {
    Type::variable(&AnyScope, node(id))
}

fn yes() -> Expression {
    Expression::literal(node(Literal::Bool(true)))
}

#[test]
fn deps_of_a_type_and_of_an_expression() {
    let mut previous = module(0);
    let p = expr(&mut previous, "p");
    let mut m = module(1);
    let t = m.declare_type(node("T".to_string()));
    m.define_type(t, Type::builtin(node(BuiltinType::Bool)));
    let u = m.declare_type(node("U".to_string()));
    m.define_type(u, ty_var(t));
    let (a, b) = (expr(&mut m, "a"), expr(&mut m, "b"));
    m.define_expr(a, yes());
    // `b : U := ((a : T) : T)` and a use of the previous module
    m.type_expr(b, ty_var(u));
    let body = Expression::typed(Expression::typed(var(a), ty_var(t)), ty_var(t));
    m.define_expr(
        b,
        Expression::typed(body, Type::builtin(node(BuiltinType::Bool))),
    );
    let c = expr(&mut m, "c");
    m.define_expr(c, Expression::typed(var(p), ty_var(t)));
    assert_eq!(m.deps(DefId::Type(t)), []);
    assert_eq!(m.deps(DefId::Type(u)), [DefId::Type(t)]);
    assert_eq!(m.deps(DefId::Expr(a)), []);
    assert_eq!(
        m.deps(DefId::Expr(b)),
        [DefId::Type(u), DefId::Expr(a), DefId::Type(t)]
    );
    assert_eq!(m.deps(DefId::Expr(c)), [DefId::Type(t)]);
}

#[test]
fn help_on_a_type_shows_a_type() {
    /// the pieces annotated as a type between brackets
    struct Types;

    impl Printer for Types {
        fn width(&self) -> usize {
            80
        }

        fn write(
            &self,
            ann: &Annotation,
            text: &str,
            out: &mut impl std::fmt::Write,
        ) -> std::fmt::Result {
            match ann {
                Annotation::TypeVariable => write!(out, "[{text}]"),
                Annotation::Keyword
                | Annotation::Symbol
                | Annotation::DefinitionVariable
                | Annotation::ExpressionVariable
                | Annotation::TypeBuiltin
                | Annotation::Number
                | Annotation::Decimal
                | Annotation::Character
                | Annotation::Boolean
                | Annotation::Documentation
                | Annotation::Comment
                | Annotation::Special(Special::Error)
                | Annotation::Special(Special::TokenKind)
                | Annotation::Special(Special::TokenIdentifier) => out.write_str(text),
            }
        }
    }

    impl DocBuilder for Types {
        fn aux(&self) -> &() {
            &()
        }

        fn grouping(&self) -> usize {
            0
        }

        fn positive_exponent(&self) -> usize {
            16
        }

        fn negative_exponent(&self) -> usize {
            3
        }
    }

    let mut m = module(0);
    let t = error_type(&mut m, "T");
    m.command(Command::help_type(&AnyScope, node(t)));
    m.define();
    let shown = Types.with_aux(&m).string_of(&m);
    assert!(shown.contains("help type [T@0.0]"), "{shown}");
}

#[test]
fn source_name_parent_and_doc() {
    let doc: Documentation = vec!["d".to_string()].into();
    let mut m = Module::new(ModuleId(1), SourceId::File("dir/b.scod".into()));
    assert_eq!(m.source(), &SourceId::File("dir/b.scod".into()));
    assert_eq!((m.name().as_str(), m.doc().is_empty()), ("b", true));
    m.set_doc_of(ModuleId(1), doc.clone());
    assert_eq!(m.doc(), &doc);
    let m = m.with_doc(Documentation::default());
    assert!(m.doc().is_empty());
}

#[test]
fn definitions_in_the_order_of_their_ids() {
    let mut m = module(0);
    let t = error_type(&mut m, "T");
    let a = m.declare_expr(node("a".to_string()));
    let b = m.declare_expr(node("b".to_string()));
    let ids: Vec<_> = m.exprs().iter().map(ExprDef::id).collect();
    assert_eq!((ids, m.types()[0].id()), (vec![a, b], t));
    assert_eq!(m.name_of(b), "b");
    assert_eq!(m.name_of(t), "T");
}

#[test]
#[should_panic(expected = "an id of this module")]
fn an_id_of_another_module() {
    let mut other = module(1);
    let t = error_type(&mut other, "T");
    let _ = &module(0)[t];
}

#[test]
fn defines_in_order_with_the_commands() {
    let mut m = module(0);
    let t = error_type(&mut m, "T");
    let a = m.declare_expr(node("a".to_string()));
    // declared, not placed: not shown
    let tmp = m.declare_expr(node("tmp".to_string()));
    m.command(Command::define_type(&m, t));
    let help = Command::help_type(&AnyScope, node(t));
    m.command(help.clone());
    m.command(Command::define_expr(&m, a));
    let kinds: Vec<_> = m.commands().iter().map(Command::kind).collect();
    assert_eq!(
        kinds,
        [
            &CommandKind::DefineType(t),
            help.kind(),
            &CommandKind::DefineExpr(a)
        ]
    );
    assert_eq!(m[tmp].name(), "tmp");
}

#[test]
fn its_own_definitions_as_scope() {
    let mut m = module(0);
    let mut other = module(1);
    let t = error_type(&mut m, "T");
    let a = m.declare_expr(node("a".to_string()));
    let u = error_type(&mut other, "U");
    let b = other.declare_expr(node("b".to_string()));
    assert!(m.has(t) && m.has(a));
    assert!(!m.has(u) && !m.has(b));
    // an id of this module not declared in it yet
    let mut longer = module(0);
    longer.declare_expr(node("a".to_string()));
    let next = longer.declare_expr(node("c".to_string()));
    assert!(!m.has(next));
}

#[test]
fn definitions_documented_by_their_id() {
    let mut m = module(0);
    let t = error_type(&mut m, "T");
    let a = m.declare_expr(node("a".to_string()));
    m.define_expr(a, Expression::error(Span::default()));
    m.set_doc_of(t, vec!["t".to_string()].into());
    m.set_doc_of(a, vec!["a".to_string()].into());
    assert_eq!(m[t].doc().lines(), ["t"]);
    assert_eq!(m[a].doc().lines(), ["a"]);
}

#[test]
#[should_panic(expected = "an id of this module")]
fn documented_with_another_module_id() {
    module(0).set_doc_of(ModuleId(1), Documentation::default());
}

#[test]
fn defined_once_every_declaration_is() {
    let mut m = module(0);
    error_type(&mut m, "T");
    assert!(!m.is_defined());
    m.define();
    assert!(m.is_defined());
}

#[test]
#[should_panic(expected = "a module is defined once")]
fn a_module_defined_twice() {
    let mut m = module(0);
    m.define();
    m.define();
}

#[test]
#[should_panic(expected = "a declared type is defined")]
fn a_type_declared_only() {
    let mut m = module(0);
    m.declare_type(node("T".to_string()));
    m.define();
}

#[test]
#[should_panic(expected = "a declared expression is defined")]
fn an_expression_declared_only() {
    let mut m = module(0);
    m.declare_expr(node("x".to_string()));
    m.define();
}

#[test]
fn each_command_printed_with_its_names() {
    let mut m = module(0);
    let t = error_type(&mut m, "T");
    let a = m.declare_expr(node("a".to_string()));
    m.define_expr(a, yes());
    let help = ir::sir::Command::Query(ir::sir::Query::Help(node("x".to_string())));
    for cmd in [
        Command::define_type(&AnyScope, t),
        Command::define_expr(&AnyScope, a),
        Command::eval(&AnyScope, a),
        Command::type_of(&AnyScope, a),
        Command::help_type(&AnyScope, node(t)),
        Command::help_expr(&AnyScope, node(a)),
        Command::left_out(help),
    ] {
        m.command(cmd);
    }
    m.define();
    let shown = ir::printer::PLAIN.with_aux(&m).string_of(&m);
    let commands = shown.split("(* --- commands --- *)\n").nth(1);
    assert_eq!(
        commands,
        Some(
            "define T@0.0\ndefine a@0.0\neval a@0.0\ntypeof a@0.0\nhelp type T@0.0\n\
             help expr a@0.0\n(* left out *) help x"
        )
    );
}

#[test]
fn ids_know_their_module() {
    let mut m = module(3);
    let t = error_type(&mut m, "T");
    let a = m.declare_expr(node("a".to_string()));
    assert_eq!((t.parent(), a.parent()), (ModuleId(3), ModuleId(3)));
}
