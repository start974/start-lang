//! `Generating`: the `lir::Module` of a `tir::Module`

use ir::builtin::Unsigned;
use ir::kir::{self, ExprStore as _};
use ir::location::{SourceId, Span};
use ir::{lir, tir};
use pass::codegen::Generating as _;

fn node<T>(value: T) -> kir::Node<T> {
    kir::Node {
        value,
        span: Span::default(),
    }
}

fn one() -> tir::Expression {
    tir::Expression::Constant(node(tir::Constant::U8(1)))
}

#[test]
fn globals_in_the_order_of_the_ids_then_main() {
    // `b := 1`, `a := b`, `Eval a`, `TypeOf b`
    let mut ids = kir::Module::new(kir::ModuleId(0), SourceId::File("m".into()));
    let mut declare = |name: &str| ids.declare_expr(node(name.to_string()));
    let [b, a, eval, type_of] = ["b", "a", "_", "_"].map(&mut declare);
    let use_of = |id| tir::Expression::Variable(node(id), tir::Type::Builtin(Unsigned::U8.into()));
    let named =
        |id, name: &str, body| tir::ExprDef::new(id, tir::Name::from(node(name.to_string())), body);
    let fresh = |id, body| tir::ExprDef::new(id, tir::Name::fresh(), body);
    let mut tir = tir::Module::new(kir::ModuleId(0), SourceId::File("m".into()));
    tir.expr(named(b, "b", one()));
    tir.expr(named(a, "a", use_of(b)));
    tir.expr(fresh(eval, use_of(a)));
    tir.expr(fresh(type_of, use_of(b)));
    for cmd in [
        tir::Command::DefineExpr(b),
        tir::Command::DefineExpr(a),
        tir::Command::Eval(eval),
        tir::Command::TypeOf(type_of),
    ] {
        tir.command(cmd);
    }
    let lir = tir.generate();
    assert_eq!(
        lir,
        lir::Module {
            globals: vec![
                lir::Global {
                    id: b,
                    symbol: "b".to_string(),
                    init: lir::Expression::Constant(lir::Constant::U8(1)),
                },
                lir::Global {
                    id: a,
                    symbol: "a".to_string(),
                    init: lir::Expression::Global(b),
                },
            ],
            // the `TypeOf` is not evaluated
            entry: lir::Entry::Evals(vec![lir::Output {
                id: eval,
                expr: lir::Expression::Global(a),
            }]),
        }
    );
}

#[test]
fn each_constant_its_type_erased() {
    let mut ids = kir::Module::new(kir::ModuleId(0), SourceId::File("m".into()));
    let [t, c] = ["t", "c"].map(|name| ids.declare_expr(node(name.to_string())));
    let mut tir = tir::Module::new(kir::ModuleId(0), SourceId::File("m".into()));
    let constants = [
        (t, node(tir::Constant::Bool(true))),
        (c, node(tir::Constant::Character('c'))),
    ];
    for (id, constant) in constants {
        let body = tir::Expression::Constant(constant);
        tir.expr(tir::ExprDef::new(id, tir::Name::fresh(), body));
        tir.command(tir::Command::DefineExpr(id));
    }
    let inits: Vec<_> = tir.generate().globals.into_iter().map(|g| g.init).collect();
    assert_eq!(
        inits,
        [
            lir::Expression::Constant(lir::Constant::Bool(true)),
            lir::Expression::Constant(lir::Constant::Character('c')),
        ]
    );
}

#[test]
fn the_main_of_a_file_of_code_is_an_output_not_a_global() {
    let mut ids = kir::Module::new(kir::ModuleId(0), SourceId::File("m".into()));
    let main = ids.declare_expr(node("main".to_string()));
    let mut tir = tir::Module::new(kir::ModuleId(0), SourceId::File("m".into()));
    tir.expr(tir::ExprDef::new(
        main,
        tir::Name::from(node("main".to_string())),
        one(),
    ));
    tir.command(tir::Command::DefineExpr(main));
    let lir = tir.with_main(main).generate();
    assert!(lir.globals.is_empty());
    assert_eq!(
        lir.entry,
        lir::Entry::Main(lir::Output {
            id: main,
            expr: lir::Expression::Constant(lir::Constant::U8(1)),
        })
    );
}
