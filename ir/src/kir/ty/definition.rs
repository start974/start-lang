use crate::kir::{Documentation, ModuleId, Node, PrettyIn, Program, Type};
use crate::location::{Span, Spanned};
use pp::pretty::*;
use std::fmt;

// ============================================================================
// Type Identifier
// ============================================================================

/// identifier of a type definition, given by the resolution: its module
/// (`parent`), and its index among the type definitions of the module (shown
/// `parent.item`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeId {
    pub(in crate::kir) parent: ModuleId,
    pub(in crate::kir) item: usize,
}

impl fmt::Display for TypeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.parent, self.item)
    }
}

// ============================================================================
// Type Definition
// ============================================================================

/// `name := ty`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDef {
    id: TypeId,
    /// defined name and its span
    name: Node<String>,
    /// span of the whole definition (`T := nat`)
    span: Span,
    doc: Option<Documentation>,
    /// none when it has an error (reported): the definition keeps its id, its
    /// uses fail without an error of their own
    ty: Option<Type>,
}

impl TypeDef {
    /// made by its module (`Module::define_type`), which gives its id:
    /// without documentation nor type (an error) until they are given
    pub(in crate::kir) fn new(id: TypeId, name: Node<String>, span: Span) -> Self {
        TypeDef {
            id,
            name,
            span,
            doc: None,
            ty: None,
        }
    }

    /// its id
    pub fn id(&self) -> TypeId {
        self.id
    }

    /// defined name and its span
    pub fn name(&self) -> &Node<String> {
        &self.name
    }

    /// its documentation
    pub fn doc(&self) -> Option<&Documentation> {
        self.doc.as_ref()
    }

    /// the type it stands for, none when it has an error
    pub fn ty(&self) -> Option<&Type> {
        self.ty.as_ref()
    }
}

/// `name@id := ty`
impl PrettyIn for TypeDef {
    fn pretty_in<'a>(&'a self, program: &'a Program, theme: &Theme) -> Doc<'a> {
        let ty = match &self.ty {
            Some(ty) => ty.pretty_in(program, theme).group(),
            None => Doc::nil(),
        };
        theme
            .ty_var(&program.reference(self.id))
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(Doc::softline().append(ty).nest(2))
    }
}

impl Spanned for TypeDef {
    fn span(&self) -> Span {
        self.span
    }
}

// ============================================================================
// Define Type
// ============================================================================

/// a type definition being made, already in its module: its id is known
/// before its type (`Module::define_type`)
#[derive(Debug)]
pub struct DefineType<'m> {
    def: &'m mut TypeDef,
}

impl<'m> DefineType<'m> {
    pub(in crate::kir) fn new(def: &'m mut TypeDef) -> Self {
        DefineType { def }
    }

    /// its id
    pub fn id(&self) -> TypeId {
        self.def.id
    }

    /// documented by `doc`
    pub fn with_doc(mut self, doc: Documentation) -> Self {
        self.set_doc(doc);
        self
    }

    /// documented by `doc`
    pub fn set_doc(&mut self, doc: Documentation) {
        self.def.doc = Some(doc);
    }

    /// standing for `ty`; without it, the definition has an error
    pub fn with_ty(mut self, ty: Type) -> Self {
        self.set_ty(ty);
        self
    }

    /// standing for `ty`; without it, the definition has an error
    pub fn set_ty(&mut self, ty: Type) {
        self.def.ty = Some(ty);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::BuiltinType;
    use crate::kir::{Command, CommandKind, In, Module};

    fn node<T>(value: T, start: usize, end: usize) -> Node<T> {
        Node {
            value,
            span: Span::new(start, end),
        }
    }

    fn nat(start: usize, end: usize) -> Type {
        Type::Builtin(node(BuiltinType::Nat, start, end))
    }

    #[test]
    fn a_type_defined_step_by_step() {
        let mut program = Program::default();
        let mut module = Module::new(program.next_id(), "m");
        let doc: Documentation = vec!["d".to_string()].into();
        let mut def = module
            .define_type(node("N".to_string(), 0, 1), Span::new(0, 8))
            .with_doc(doc.clone());
        // the id is known before the type
        let id = def.id();
        def.set_ty(nat(5, 8));
        module.command(Command {
            kind: CommandKind::Define(id.into()),
            span: Span::new(0, 9),
        });
        program.add(module);

        let n = program.ty(id);
        assert_eq!((n.id(), id.to_string()), (id, "0.0".to_string()));
        assert_eq!(n.name().value, "N");
        assert_eq!((n.doc(), n.span()), (Some(&doc), Span::new(0, 8)));
        assert_eq!(n.ty(), Some(&nat(5, 8)));
        let shown = In {
            value: program.module(id.parent),
            program: &program,
        };
        assert_eq!(
            shown.make_string(&Theme::default()),
            "(** d *)\nType N@0.0 := nat."
        );
    }

    #[test]
    fn without_a_type_it_has_an_error() {
        let mut module = Module::new(ModuleId(0), "m");
        let id = module
            .define_type(node("E".to_string(), 0, 1), Span::new(0, 4))
            .id();
        let def = module.ty(id);
        assert_eq!((def.ty(), def.doc()), (None, None));
    }

    #[test]
    fn set_again_the_last_wins() {
        let mut module = Module::new(ModuleId(0), "m");
        let mut def = module.define_type(node("N".to_string(), 0, 1), Span::new(0, 1));
        def.set_doc(vec!["a".to_string()].into());
        let id = def.with_doc(vec!["b".to_string()].into()).id();
        assert_eq!(module.ty(id).doc(), Some(&vec!["b".to_string()].into()));
    }
}
