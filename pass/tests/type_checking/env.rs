//! `Env`: a sub env sees its parent

use ir::builtin::{Integer, Unsigned};
use ir::kir;
use ir::kir::{ExprStore as _, TypeStore as _};
use ir::location::{SourceId, Span};
use ir::sir;
use ir::tir;
use ir::tir::TypeEnv as _;
use ir::tir::ty::BuiltinType;
use pass::type_checking::Env;

fn name(value: &str) -> sir::Node<String> {
    sir::Node {
        value: value.to_string(),
        span: Span::new(0, 1),
    }
}

#[test]
fn a_sub_env_sees_its_parent() {
    let mut module = kir::Module::new(kir::ModuleId(0), SourceId::Tui(0));
    let a = module.declare_expr(name("a"));
    let t = module.declare_type(name("T"));
    let (unsigned, char_) = (
        tir::Type::Builtin(BuiltinType::Integer(Integer::Unsigned(Unsigned::U8))),
        tir::Type::Builtin(BuiltinType::Char),
    );
    let mut env = Env::default();
    env.declare_expr(a, unsigned);
    env.sub(|sub| {
        sub.declare_type(t, char_);
        // the parent seen, a declaration of the sub env shadows it
        assert_eq!(sub.expr(a), Some(&unsigned));
        sub.declare_expr(a, char_);
        assert_eq!(sub.expr(a), Some(&char_));
        assert_eq!(sub.ty(t), Some(&char_));
    });
    // the parent unchanged
    assert_eq!(env.expr(a), Some(&unsigned));
    assert_eq!(env.ty(t), None);
}
