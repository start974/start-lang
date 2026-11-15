use crate::kir::module::{documentation, module_name};
use crate::kir::reference;
use crate::location::SourceId;
use crate::tir::{
    Command, Documentation, Documented, ExprDef, ExprId, ModuleId, Named, NamedStore, Names,
    PrettyIn, Scope, TypeDef, TypeId,
};
use pp::pretty::*;
use std::ops::Index;

// ============================================================================
// Module
// ============================================================================

/// a typed module (a file, or an input of the TUI), as `kir::Module`: its
/// definitions, each one at the index of its id, and its commands in source
/// order, those of `kir`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    id: ModuleId,
    /// where it comes from
    source: SourceId,
    /// made from `source`
    name: String,
    /// empty when there is none
    doc: Documentation,
    /// indexed by the `item` of an `ExprId`
    exprs: Vec<ExprDef>,
    /// indexed by the `item` of a `TypeId`
    types: Vec<TypeDef>,
    commands: Vec<Command>,
}

impl Module {
    /// the module `id`, of an unknown source, without documentation,
    /// definitions nor commands
    pub fn new(id: ModuleId) -> Self {
        let source = SourceId::default();
        Module {
            id,
            name: module_name(&source),
            source,
            doc: Documentation::default(),
            exprs: Vec::new(),
            types: Vec::new(),
            commands: Vec::new(),
        }
    }

    /// coming from `source`, replacing its source and the name made from it
    pub fn set_source(&mut self, source: SourceId) {
        self.name = module_name(&source);
        self.source = source;
    }

    /// coming from `source`, replacing its source and the name made from it
    pub fn with_source(mut self, source: SourceId) -> Self {
        self.set_source(source);
        self
    }

    /// its id
    pub fn id(&self) -> ModuleId {
        self.id
    }

    /// where it comes from
    pub fn source(&self) -> &SourceId {
        &self.source
    }

    /// its expression definitions, in the order of their ids
    pub fn exprs(&self) -> &[ExprDef] {
        &self.exprs
    }

    /// its type definitions, in the order of their ids
    pub fn types(&self) -> &[TypeDef] {
        &self.types
    }

    /// its commands, in source order
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// add `def` after the others; panics if it is not the next id of the
    /// module (a bug of the caller: the definitions come in the order of
    /// their ids)
    pub fn expr(&mut self, def: ExprDef) {
        let id = def.id();
        assert_eq!(
            (id.parent, id.item),
            (self.id, self.exprs.len()),
            "the next id"
        );
        self.exprs.push(def);
    }

    /// as `expr`, for a type
    pub fn ty(&mut self, def: TypeDef) {
        let id = def.id();
        assert_eq!(
            (id.parent, id.item),
            (self.id, self.types.len()),
            "the next id"
        );
        self.types.push(def);
    }

    /// add `cmd` after the other commands; panics if it is a definition,
    /// an `Eval` or a `TypeOf` of a definition the module does not have (a
    /// bug of the caller: ids are made by `kir`)
    pub fn command(&mut self, cmd: Command) {
        let own = match &cmd {
            Command::DefineType(id) => self.has(*id),
            Command::DefineExpr(id) | Command::Eval(id) | Command::TypeOf(id) => self.has(*id),
            Command::HelpType(_) | Command::HelpExpr(_) => true,
        };
        assert!(own, "a definition of the module");
        self.commands.push(cmd);
    }

    /// a command: a definition after its documentation
    fn pretty_command<'a>(
        &'a self,
        cmd: &'a Command,
        names: &'a dyn Names,
        theme: &Theme,
    ) -> Doc<'a> {
        let (doc, keyword, body) = match cmd {
            Command::DefineExpr(id) => {
                let def = &self[*id];
                let doc = documentation(def.doc(), theme);
                (doc, "Definition", def.pretty_in(names, theme))
            }
            Command::DefineType(id) => {
                let def = &self[*id];
                let doc = documentation(def.doc(), theme);
                (doc, "Type", def.pretty_in(names, theme))
            }
            Command::Eval(id) => (Doc::nil(), "Eval", self[*id].body().pretty_in(names, theme)),
            Command::TypeOf(id) => (
                Doc::nil(),
                "TypeOf",
                self[*id].body().pretty_in(names, theme),
            ),
            Command::HelpType(var) => {
                let name = theme.ty_var(&reference(names, var.value));
                (Doc::nil(), "Help", name)
            }
            Command::HelpExpr(var) => {
                let name = theme.expr_var(&reference(names, var.value));
                (Doc::nil(), "Help", name)
            }
        };
        doc.append(
            theme
                .keyword(&keyword)
                .append(Doc::space())
                .append(body)
                .append(theme.operator(&"."))
                .group(),
        )
    }
}

/// the commands; the uses are named from `names`
impl PrettyIn for Module {
    fn pretty_in<'a>(&'a self, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        Doc::intersperse(
            self.commands
                .iter()
                .map(|cmd| self.pretty_command(cmd, names, theme)),
            Doc::hardline(),
        )
    }
}

/// the expression definition `id`, of this module
impl Index<ExprId> for Module {
    type Output = ExprDef;

    fn index(&self, id: ExprId) -> &ExprDef {
        assert_eq!(id.parent, self.id, "an id of this module");
        &self.exprs[id.item]
    }
}

/// the type definition `id`, of this module
impl Index<TypeId> for Module {
    type Output = TypeDef;

    fn index(&self, id: TypeId) -> &TypeDef {
        assert_eq!(id.parent, self.id, "an id of this module");
        &self.types[id.item]
    }
}

/// its own definitions: a command is only made of ids of its scope
impl Scope<ExprId> for Module {
    fn has(&self, id: ExprId) -> bool {
        id.parent == self.id && id.item < self.exprs.len()
    }
}

impl Scope<TypeId> for Module {
    fn has(&self, id: TypeId) -> bool {
        id.parent == self.id && id.item < self.types.len()
    }
}

impl Documented for Module {
    fn doc(&self) -> &Documentation {
        &self.doc
    }

    fn set_doc(&mut self, doc: Documentation) {
        self.doc = doc;
    }
}

impl Named for Module {
    fn name(&self) -> &str {
        &self.name
    }
}

impl NamedStore<ExprId> for Module {
    fn name_of(&self, id: ExprId) -> &str {
        self[id].name()
    }
}

impl NamedStore<TypeId> for Module {
    fn name_of(&self, id: TypeId) -> &str {
        self[id].name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::BuiltinType;
    use crate::kir::{self, ExprStore as _, TypeStore as _};
    use crate::location::Span;
    use crate::tir::{
        Constant, ExprHelp, Expression, In, Mismatch, Name, Node, Type, TypeAnnotation, TypeEnv,
        TypeHelp, Typed as _,
    };

    fn node<T>(value: T) -> Node<T> {
        Node {
            value,
            span: Span::default(),
        }
    }

    fn source() -> SourceId {
        SourceId::File("m".into())
    }

    fn three() -> Expression {
        Expression::Constant(Constant::Number(node(3u8.into())))
    }

    /// the types of `T`, `U`: `nat`
    struct Types;

    impl TypeEnv for Types {
        fn ty(&self, _: TypeId) -> Option<&Type> {
            Some(BuiltinType::Nat.into())
        }
    }

    #[test]
    fn definitions_by_id_printed_as_given() {
        let doc: Documentation = vec!["d".to_string()].into();
        let mut ids = kir::Module::new(ModuleId(0), source());
        let t = ids.declare_type(node("T".to_string()), Span::default());
        let u = ids.declare_type(node("U".to_string()), Span::default());
        let a = ids.declare_expr(node("a".to_string()), Span::default());
        let b = ids.declare_expr(node("b".to_string()), Span::default());
        let eval = ids.declare_expr(Name::Fresh, Span::default());
        let mut m = Module::new(ModuleId(0))
            .with_source(source())
            .with_doc(vec!["m".to_string()].into());
        let nat = TypeAnnotation::Builtin(node(BuiltinType::Nat));
        let of_t = TypeAnnotation::Variable(node(t));
        m.ty(TypeDef::new(t, node("T".to_string()), nat).with_doc(doc.clone()));
        // `U := T`, as given
        m.ty(TypeDef::new(u, node("U".to_string()), of_t.clone()));
        let name = |name: &str| Name::Source(node(name.to_string()));
        m.expr(ExprDef::new(a, three()).with_name(name("a")).with_doc(doc));
        let def = ExprDef::new(b, three()).with_name(name("b"));
        m.expr(def.with_ty(of_t, &Types).unwrap());
        m.expr(ExprDef::new(eval, three()));
        for cmd in [
            Command::DefineType(t),
            Command::DefineType(u),
            Command::DefineExpr(a),
            Command::DefineExpr(b),
            Command::Eval(eval),
            Command::HelpType(node(t)),
        ] {
            m.command(cmd);
        }
        assert_eq!(
            (m.id(), m.source(), m.name()),
            (ModuleId(0), &source(), "m")
        );
        assert_eq!(
            (m.exprs().len(), m.types().len(), m.doc().lines().len()),
            (3, 2, 1)
        );
        assert_eq!((m.name_of(eval), m.name_of(t)), ("_", "T"));
        let theme = Theme::default();
        let shown = In {
            value: &m,
            names: &m,
        };
        assert_eq!(
            shown.make_string(&theme),
            "(** d *)\nType T@0.0 := nat.\nType U@0.1 := T@0.0.\n(** d *)\nDefinition a@0.0 : nat := 3.\nDefinition b@0.1 : T@0.0 := 3.\nEval 3.\nHelp T@0.0."
        );
        // the answers of a `Help`: the type of the body, or as given
        let help = |id| ExprHelp {
            def: &m[id],
            names: &m,
        };
        assert_eq!(help(a).make_string(&theme), "a : nat\n  d");
        assert_eq!(help(b).make_string(&theme), "b : T");
        assert_eq!(m[b].ty(), &Type::Builtin(BuiltinType::Nat));
        let help = |id| TypeHelp {
            def: &m[id],
            names: &m,
        };
        assert_eq!(help(t).make_string(&theme), "T := nat\n  d");
        assert_eq!(help(u).make_string(&theme), "U := T");
    }

    #[test]
    fn a_body_of_another_type_refused() {
        let mut ids = kir::Module::new(ModuleId(0), source());
        let a = ids.declare_expr(node("a".to_string()), Span::default());
        let char_ = TypeAnnotation::Builtin(node(BuiltinType::Char));
        let refused = ExprDef::new(a, three()).with_ty(char_, &Types);
        assert_eq!(
            refused.err(),
            Some(Mismatch {
                expected: Type::Builtin(BuiltinType::Char),
                found: Type::Builtin(BuiltinType::Nat),
                span: Span::default(),
            })
        );
    }

    #[test]
    #[should_panic(expected = "the next id")]
    fn a_definition_out_of_order() {
        let mut ids = kir::Module::new(ModuleId(0), source());
        ids.declare_expr(node("a".to_string()), Span::default());
        let b = ids.declare_expr(node("b".to_string()), Span::default());
        let name = Name::Source(node("b".to_string()));
        let def = ExprDef::new(b, three()).with_name(name);
        Module::new(ModuleId(0)).with_source(source()).expr(def);
    }

    #[test]
    #[should_panic(expected = "a definition of the module")]
    fn a_command_of_another_module() {
        let mut ids = kir::Module::new(ModuleId(1), source());
        let a = ids.declare_expr(node("a".to_string()), Span::default());
        Module::new(ModuleId(0)).command(Command::Eval(a));
    }

    #[test]
    fn the_name_made_from_the_source() {
        let module = Module::new(ModuleId(0));
        assert_eq!(
            (module.source(), module.name()),
            (&SourceId::Unknown, "unknown")
        );
        let module = module.with_source(source());
        assert_eq!((module.source(), module.name()), (&source(), "m"));
    }
}
