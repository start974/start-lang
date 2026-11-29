//! `Type`: each kind, built in its scope

use ir::builtin::{Integer, Type as BuiltinType, Unsigned};
use ir::kir::printer::{In, Plain, Printer};
use ir::kir::{Module, ModuleId, Node, Scope, Type, TypeId, TypeKind, TypeStore};
use ir::location::{SourceId, Span, Spanned as _};

/// a scope of one type definition
struct Only(TypeId);

impl Scope<TypeId> for Only {
    fn has(&self, id: TypeId) -> bool {
        id == self.0
    }
}

fn node<T>(value: T, start: u32, end: u32) -> Node<T> {
    Node {
        value,
        span: Span::new(start, end),
    }
}

/// a module defining the type `N`
fn module() -> (Module, TypeId) {
    let mut module = Module::new(ModuleId(0), SourceId::File("m".into()));
    let n = module.declare_type(node("N".to_string(), 0, 1));
    module.define_type(
        n,
        Type::builtin(node(
            BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
            5,
            8,
        )),
    );
    module.define();
    (module, n)
}

#[test]
fn a_builtin_as_written() {
    let (module, _) = module();
    let unsigned = Type::builtin(node(
        BuiltinType::Integer(Integer::Unsigned(Unsigned::U8)),
        3,
        6,
    ));
    let shown = In {
        value: &unsigned,
        names: &module,
    };
    assert_eq!(Plain.string_of(&shown), "u8");
    assert_eq!(unsigned.span(), Span::new(3, 6));
}

#[test]
fn a_variable_with_the_name_of_its_definition() {
    let (module, n) = module();
    assert_eq!(n.to_string(), "0.0");
    let var = Type::variable(&Only(n), node(n, 10, 11));
    assert_eq!(var.kind(), &TypeKind::Variable(node(n, 10, 11)));
    let shown = In {
        value: &var,
        names: &module,
    };
    assert_eq!(Plain.string_of(&shown), "N@0.0");
    assert_eq!(var.span(), Span::new(10, 11));
}

#[test]
fn an_error_at_its_span() {
    let (module, _) = module();
    let error = Type::error(Span::new(2, 5));
    assert_eq!(error.kind(), &TypeKind::Error(Span::new(2, 5)));
    assert_eq!(error.span(), Span::new(2, 5));
    let shown = In {
        value: &error,
        names: &module,
    };
    assert_eq!(Plain.string_of(&shown), "<error>");
}

#[test]
#[should_panic(expected = "a type of the scope")]
fn a_variable_outside_its_scope() {
    let (_, n) = module();
    let mut module = Module::new(ModuleId(1), SourceId::File("m2".into()));
    let m = module.declare_type(node("M".to_string(), 0, 1));
    Type::variable(&Only(n), node(m, 0, 1));
}
