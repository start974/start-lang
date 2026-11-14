use crate::kir::{
    Command, CommandKind, DefId, Documentation, Documented, DocumentedStore, ExprDef, ExprId,
    ExprStore, Expression, ExpressionKind, Name, Named, NamedStore, Names, Node, PrettyIn, Scope,
    Type, TypeDef, TypeId, TypeKind, TypeStore, reference,
};
use crate::location::{SourceId, Span};
use pp::pretty::*;
use std::fmt;
use std::ops::Index;
use std::path::Path;

// ============================================================================
// Module Identifiers
// ============================================================================

/// identifier of a module, given by its maker (the resolution): its index
/// among the modules resolved so far (the inputs of the TUI)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleId(pub usize);

impl fmt::Display for ModuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ============================================================================
// Order of the definitions
// ============================================================================

/// the definitions of a module, each one after the ones it uses
/// (`Module::order`): iterated in that order
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order(Vec<DefId>);

impl Order {
    /// the definitions, in order
    pub fn iter(&self) -> impl Iterator<Item = DefId> + '_ {
        self.0.iter().copied()
    }
}

impl IntoIterator for Order {
    type Item = DefId;
    type IntoIter = std::vec::IntoIter<DefId>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// definitions that use each other (`Module::order`): each one uses the
/// next, the last one the first
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cycle(Vec<DefId>);

impl Cycle {
    /// its definitions, in the order of the uses
    pub fn defs(&self) -> &[DefId] {
        &self.0
    }
}

// ============================================================================
// Module
// ============================================================================

/// a module (a file, or an input of the TUI): its definitions, each one at
/// the index of its id, and its commands in source order (a definition is
/// there as its place in the order, `Define`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    /// private: the ids of its definitions hold it
    id: ModuleId,
    /// where it comes from
    source: SourceId,
    /// made from `source`: `module_name`
    name: String,
    /// the first `(** … *)` of the module, followed by a blank line; empty
    /// when there is none
    doc: Documentation,
    /// indexed by the `item` of an `ExprId`
    exprs: Vec<ExprDef>,
    /// indexed by the `item` of a `TypeId`
    types: Vec<TypeDef>,
    /// private: a `Define` is of a definition of the module
    commands: Vec<Command>,
    /// built: every declaration defined or left out (`define`)
    defined: bool,
}

impl Module {
    /// the module `id` of `source`, without documentation, definitions nor
    /// commands
    pub fn new(id: ModuleId, source: SourceId) -> Self {
        Module {
            id,
            name: module_name(&source),
            source,
            doc: Documentation::default(),
            exprs: Vec::new(),
            types: Vec::new(),
            commands: Vec::new(),
            defined: false,
        }
    }

    /// its id
    pub fn id(&self) -> ModuleId {
        self.id
    }

    /// where it comes from
    pub fn source(&self) -> &SourceId {
        &self.source
    }

    /// its commands, in source order
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// add `cmd` after the other commands
    pub fn command(&mut self, cmd: Command) {
        self.commands.push(cmd);
    }

    /// as `expr`, to change it
    fn expr_mut(&mut self, id: ExprId) -> &mut ExprDef {
        assert_eq!(id.parent, self.id, "an id of this module");
        &mut self.exprs[id.item]
    }

    /// as `ty`, to change it
    fn ty_mut(&mut self, id: TypeId) -> &mut TypeDef {
        assert_eq!(id.parent, self.id, "an id of this module");
        &mut self.types[id.item]
    }

    /// built: every declaration defined or left out
    pub fn is_defined(&self) -> bool {
        self.defined
    }

    /// built: panics if a declaration is neither defined nor left out, or if
    /// it is already defined
    pub fn define(&mut self) {
        assert!(!self.defined, "a module is defined once");
        assert!(
            self.types.iter().all(|def| !def.state.is_pending()),
            "a declared type is defined or left out"
        );
        assert!(
            self.exprs.iter().all(|def| !def.state.is_pending()),
            "a declared expression is defined or left out"
        );
        self.defined = true;
    }

    /// its expression definitions, in the order of their ids
    pub fn exprs(&self) -> &[ExprDef] {
        &self.exprs
    }

    /// its type definitions, in the order of their ids
    pub fn types(&self) -> &[TypeDef] {
        &self.types
    }

    /// the definitions of this module `def` uses (its written type, its
    /// body), each one once, in the order of the uses; a use of a previous
    /// module is not an edge: that module is complete
    pub fn deps(&self, def: DefId) -> Vec<DefId> {
        let mut deps = Vec::new();
        match def {
            DefId::Expr(id) => {
                let e = &self[id];
                e.ty().inspect(|ty| self.type_deps(ty, &mut deps));
                e.body().inspect(|body| self.expr_deps(body, &mut deps));
            }
            DefId::Type(id) => {
                self[id].ty().inspect(|ty| self.type_deps(ty, &mut deps));
            }
        }
        deps
    }

    /// `dep` added to `deps`, if of this module and not there yet
    fn dep(&self, dep: DefId, deps: &mut Vec<DefId>) {
        let here = match dep {
            DefId::Expr(id) => id.parent == self.id,
            DefId::Type(id) => id.parent == self.id,
        };
        if here && !deps.contains(&dep) {
            deps.push(dep);
        }
    }

    /// the uses of `expr`, added to `deps`
    fn expr_deps(&self, expr: &Expression, deps: &mut Vec<DefId>) {
        match expr.kind() {
            ExpressionKind::Constant(_) | ExpressionKind::Error(_) => {}
            ExpressionKind::Variable(var) => self.dep(DefId::Expr(var.value), deps),
            ExpressionKind::Typed { expr, ty } => {
                self.expr_deps(expr, deps);
                self.type_deps(ty, deps);
            }
        }
    }

    /// the uses of `ty`, added to `deps`
    fn type_deps(&self, ty: &Type, deps: &mut Vec<DefId>) {
        match ty.kind() {
            TypeKind::Builtin(_) | TypeKind::Error(_) => {}
            TypeKind::Variable(var) => self.dep(DefId::Type(var.value), deps),
        }
    }

    /// its definitions in the order of the dependencies, each one after the
    /// ones it uses, in the order of the commands where it does not matter
    /// (then the definitions not placed, by id); or the definitions of a
    /// cycle, in the order of the uses
    pub fn order(&self) -> Result<Order, Cycle> {
        let placed = self.commands.iter().filter_map(|cmd| match *cmd.kind() {
            CommandKind::DefineExpr(id) | CommandKind::Eval(id) | CommandKind::TypeOf(id) => {
                Some(DefId::Expr(id))
            }
            CommandKind::DefineType(id) => Some(DefId::Type(id)),
            CommandKind::HelpExpr(_) | CommandKind::HelpType(_) | CommandKind::LeftOut(_) => None,
        });
        let types = self.types.iter().map(|def| DefId::Type(def.id()));
        let exprs = self.exprs.iter().map(|def| DefId::Expr(def.id()));
        let (mut path, mut order) = (Vec::new(), Vec::new());
        for def in placed.chain(types).chain(exprs) {
            self.visit(def, &mut path, &mut order)?;
        }
        Ok(Order(order))
    }

    /// `def` added to `order` after its dependencies; `path`, the definitions
    /// being visited, gives the cycle
    // shortcut: `contains` on vectors is quadratic, a set if modules grow large
    fn visit(
        &self,
        def: DefId,
        path: &mut Vec<DefId>,
        order: &mut Vec<DefId>,
    ) -> Result<(), Cycle> {
        if order.contains(&def) {
            return Ok(());
        }
        if let Some(start) = path.iter().position(|d| *d == def) {
            return Err(Cycle(path[start..].to_vec()));
        }
        path.push(def);
        for dep in self.deps(def) {
            self.visit(dep, path, order)?;
        }
        path.pop();
        order.push(def);
        Ok(())
    }

    /// the body of the expression definition `id`, nothing if it has none
    fn body_in<'a>(&'a self, id: ExprId, names: &'a dyn Names, theme: &Theme) -> Doc<'a> {
        match self[id].body() {
            Some(body) => body.pretty_in(names, theme),
            None => Doc::nil(),
        }
    }

    /// a command: a definition after its documentation
    fn pretty_command<'a>(
        &'a self,
        cmd: &'a Command,
        names: &'a dyn Names,
        theme: &Theme,
    ) -> Doc<'a> {
        let (doc, keyword, body) = match cmd.kind() {
            CommandKind::LeftOut(cmd) => {
                return Doc::text("(* left out *) ").append(cmd.pretty(theme));
            }
            CommandKind::DefineExpr(id) => {
                let def = &self[*id];
                let doc = documentation(def.doc(), theme);
                (doc, "Definition", def.pretty_in(names, theme))
            }
            CommandKind::DefineType(id) => {
                let def = &self[*id];
                let doc = documentation(def.doc(), theme);
                (doc, "Type", def.pretty_in(names, theme))
            }
            CommandKind::Eval(id) => (Doc::nil(), "Eval", self.body_in(*id, names, theme)),
            CommandKind::TypeOf(id) => (Doc::nil(), "TypeOf", self.body_in(*id, names, theme)),
            CommandKind::HelpType(var) => {
                let name = theme.ty_var(&reference(names, var.value));
                (Doc::nil(), "Help", name)
            }
            CommandKind::HelpExpr(var) => {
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

/// `(** doc *)` and a new line, if `doc` is not empty
pub(crate) fn documentation<'a>(doc: &'a Documentation, theme: &Theme) -> Doc<'a> {
    if doc.is_empty() {
        return Doc::nil();
    }
    theme
        .documentation(&"(**")
        .append(Doc::space())
        .append(doc.pretty(theme))
        .append(Doc::space())
        .append(theme.documentation(&"*)"))
        .append(Doc::hardline())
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

/// its expression definitions, in the order of their declarations
impl ExprStore for Module {
    fn declare_expr(&mut self, name: impl Into<Name>, span: Span) -> ExprId {
        let id = ExprId {
            parent: self.id,
            item: self.exprs.len(),
        };
        self.exprs.push(ExprDef::new(id, name.into(), span));
        id
    }

    fn type_expr(&mut self, id: ExprId, ty: Type) {
        self.expr_mut(id).set_ty(ty);
    }

    fn define_expr(&mut self, id: ExprId, body: Expression) {
        self.expr_mut(id).state.define(body);
    }

    fn leave_out_expr(&mut self, id: ExprId) {
        self.expr_mut(id).state.leave_out();
    }
}

/// its type definitions, in the order of their declarations
impl TypeStore for Module {
    fn declare_type(&mut self, name: Node<String>, span: Span) -> TypeId {
        let id = TypeId {
            parent: self.id,
            item: self.types.len(),
        };
        self.types.push(TypeDef::new(id, name, span));
        id
    }

    fn define_type(&mut self, id: TypeId, ty: Type) {
        self.ty_mut(id).state.define(ty);
    }

    fn leave_out_type(&mut self, id: TypeId) {
        self.ty_mut(id).state.leave_out();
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

/// its own expression definitions: the scope of a `DefineExpr`
impl Scope<ExprId> for Module {
    fn has(&self, id: ExprId) -> bool {
        id.parent == self.id && id.item < self.exprs.len()
    }
}

/// its own type definitions: the scope of a `DefineType`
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

/// the name of the module a source makes: a file or a URL (LSP) named after
/// its stem (`file:///dir/main.st` is `main`), an input of the TUI after its
/// name (`input 3` is `input_3`); `unknown` without a name (`..`)
pub(crate) fn module_name(source: &SourceId) -> String {
    let stem = |path: &Path| {
        path.file_stem().map_or_else(
            || "unknown".to_string(),
            |stem| stem.to_string_lossy().into_owned(),
        )
    };
    match source {
        SourceId::File(path) => stem(path),
        SourceId::Url(url) => stem(Path::new(url)).replace(' ', "_"),
        SourceId::Tui(n) => format!("input_{n}"),
        SourceId::Unknown => "unknown".to_string(),
    }
}

/// itself (its own id only) and its definitions
impl DocumentedStore<ModuleId> for Module {
    fn set_doc_of(&mut self, id: ModuleId, doc: Documentation) {
        assert_eq!(id, self.id, "an id of this module");
        self.set_doc(doc);
    }
}

impl DocumentedStore<ExprId> for Module {
    fn set_doc_of(&mut self, id: ExprId, doc: Documentation) {
        self.expr_mut(id).set_doc(doc);
    }
}

impl DocumentedStore<TypeId> for Module {
    fn set_doc_of(&mut self, id: TypeId, doc: Documentation) {
        self.ty_mut(id).set_doc(doc);
    }
}

/// itself (its own id only) and its definitions
impl NamedStore<ModuleId> for Module {
    fn name_of(&self, id: ModuleId) -> &str {
        assert_eq!(id, self.id, "an id of this module");
        self.name()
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
    use crate::kir::{AnyScope, In};
    use pp::StreamColored;

    fn node<T>(value: T) -> Node<T> {
        Node {
            value,
            span: Span::default(),
        }
    }

    fn module(id: usize) -> Module {
        Module::new(ModuleId(id), SourceId::File("m".into()))
    }

    /// the type `name`, left out
    fn left_out_type(module: &mut Module, name: &str) -> TypeId {
        let id = module.declare_type(node(name.to_string()), Span::default());
        module.leave_out_type(id);
        id
    }

    fn colored(doc: Doc<'_>) -> String {
        let mut text = String::new();
        doc.render_raw(80, &mut StreamColored::new(&mut text))
            .expect("writing to a String cannot fail");
        text
    }

    /// the expression `name`, declared
    fn expr(module: &mut Module, name: &str) -> ExprId {
        module.declare_expr(node(name.to_string()), Span::default())
    }

    fn var(id: ExprId) -> Expression {
        Expression::variable(&AnyScope, node(id))
    }

    fn ty_var(id: TypeId) -> Type {
        Type::variable(&AnyScope, node(id))
    }

    fn yes() -> Expression {
        Expression::constant(crate::kir::Constant::Bool(node(true)))
    }

    #[test]
    fn deps_of_a_type_and_of_an_expression() {
        let mut previous = module(0);
        let p = expr(&mut previous, "p");
        let mut m = module(1);
        let t = m.declare_type(node("T".to_string()), Span::default());
        m.define_type(t, Type::builtin(node(crate::common::BuiltinType::Bool)));
        let u = m.declare_type(node("U".to_string()), Span::default());
        m.define_type(u, ty_var(t));
        let (a, b) = (expr(&mut m, "a"), expr(&mut m, "b"));
        m.define_expr(a, yes());
        // `b : U := ((a : T) : T)` and a use of the previous module
        m.type_expr(b, ty_var(u));
        let body = Expression::typed(Expression::typed(var(a), ty_var(t)), ty_var(t));
        m.define_expr(
            b,
            Expression::typed(body, Type::builtin(node(crate::common::BuiltinType::Bool))),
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
    fn order_after_the_uses_else_as_the_commands() {
        let mut m = module(0);
        let (a, b, e) = (expr(&mut m, "a"), expr(&mut m, "b"), expr(&mut m, "_"));
        let t = left_out_type(&mut m, "T");
        // not placed: last
        let tmp = expr(&mut m, "tmp");
        m.define_expr(tmp, yes());
        // `Def a := b. Eval a. Type T. Def b := true.`, `a` placed first
        m.define_expr(a, var(b));
        m.define_expr(e, var(a));
        m.define_expr(b, yes());
        m.command(Command::define_expr(&m, a));
        m.command(Command::eval(&m, e));
        m.command(Command::help_type(&AnyScope, node(t)));
        m.command(Command::define_type(&m, t));
        m.command(Command::define_expr(&m, b));
        let order = m.order().expect("no cycle");
        let expected = [
            DefId::Expr(b),
            DefId::Expr(a),
            DefId::Expr(e),
            DefId::Type(t),
            DefId::Expr(tmp),
        ];
        assert!(order.iter().eq(expected));
        assert!(order.into_iter().eq(expected));
    }

    #[test]
    fn a_cycle_in_the_order_of_the_uses() {
        let mut m = module(0);
        let (a, b, c) = (expr(&mut m, "a"), expr(&mut m, "b"), expr(&mut m, "c"));
        // `c := a`, `a := b`, `b := a`: the cycle is `a`, `b`
        m.define_expr(c, var(a));
        m.define_expr(a, var(b));
        m.define_expr(b, var(a));
        m.command(Command::define_expr(&m, c));
        let cycle = m.order().expect_err("a cycle");
        assert_eq!(cycle.defs(), [DefId::Expr(a), DefId::Expr(b)]);
    }

    #[test]
    fn help_on_a_type_shows_a_type() {
        let mut m = module(0);
        let t = left_out_type(&mut m, "T");
        m.command(Command::help_type(&AnyScope, node(t)));
        m.define();
        let theme = Theme::colored();
        let shown = In {
            value: &m,
            names: &m,
        };
        assert!(
            shown
                .make_string(&theme)
                .contains(&colored(theme.ty_var(&"T@0.0")))
        );
    }

    #[test]
    fn source_name_parent_and_doc() {
        let doc: Documentation = vec!["d".to_string()].into();
        let mut m = Module::new(ModuleId(1), SourceId::File("dir/b.scod".into()));
        assert_eq!(m.source(), &SourceId::File("dir/b.scod".into()));
        assert_eq!(
            (m.name(), m.name_of(ModuleId(1)), m.doc().is_empty()),
            ("b", "b", true)
        );
        m.set_doc_of(ModuleId(1), doc.clone());
        assert_eq!(m.doc(), &doc);
        let m = m.with_doc(Documentation::default());
        assert!(m.doc().is_empty());
        let m = m.with_doc_of(ModuleId(1), doc.clone());
        assert_eq!(m.doc(), &doc);
    }

    #[test]
    fn definitions_in_the_order_of_their_ids() {
        let mut m = module(0);
        let t = left_out_type(&mut m, "T");
        let a = m.declare_expr(node("a".to_string()), Span::default());
        let b = m.declare_expr(node("b".to_string()), Span::default());
        let ids: Vec<_> = m.exprs().iter().map(ExprDef::id).collect();
        assert_eq!((ids, m.types()[0].id()), (vec![a, b], t));
        assert_eq!(m.name_of(b), "b");
        assert_eq!(m.name_of(t), "T");
    }

    #[test]
    #[should_panic(expected = "an id of this module")]
    fn an_id_of_another_module() {
        let mut other = module(1);
        let t = left_out_type(&mut other, "T");
        let _ = &module(0)[t];
    }

    #[test]
    fn defines_in_order_with_the_commands() {
        let mut m = module(0);
        let t = left_out_type(&mut m, "T");
        let a = m.declare_expr(node("a".to_string()), Span::default());
        // declared, not placed: not shown
        let tmp = m.declare_expr(node("tmp".to_string()), Span::default());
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
        let t = left_out_type(&mut m, "T");
        let a = m.declare_expr(node("a".to_string()), Span::default());
        let u = left_out_type(&mut other, "U");
        let b = other.declare_expr(node("b".to_string()), Span::default());
        assert!(m.has(t) && m.has(a));
        assert!(!m.has(u) && !m.has(b));
        // an id of this module not declared in it yet
        let mut longer = module(0);
        longer.declare_expr(node("a".to_string()), Span::default());
        let next = longer.declare_expr(node("c".to_string()), Span::default());
        assert!(!m.has(next));
    }

    #[test]
    fn definitions_documented_by_their_id() {
        let mut m = module(0);
        let t = left_out_type(&mut m, "T");
        let a = m.declare_expr(node("a".to_string()), Span::default());
        m.leave_out_expr(a);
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
        left_out_type(&mut m, "T");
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
    #[should_panic(expected = "a declared type is defined or left out")]
    fn a_type_declared_only() {
        let mut m = module(0);
        m.declare_type(node("T".to_string()), Span::default());
        m.define();
    }

    #[test]
    #[should_panic(expected = "a declared expression is defined or left out")]
    fn an_expression_declared_only() {
        let mut m = module(0);
        m.declare_expr(node("x".to_string()), Span::default());
        m.define();
    }

    #[test]
    fn names_of_the_modules() {
        let cases = [
            (SourceId::Url("input 3".into()), "input_3"),
            // a document of the LSP: its stem, not the whole URL
            (
                SourceId::Url("file:///home/me/project/main.st".into()),
                "main",
            ),
            (SourceId::Tui(2), "input_2"),
            (SourceId::Unknown, "unknown"),
            // a path without a file name
            (SourceId::File(std::path::PathBuf::from("..")), "unknown"),
            (SourceId::File(std::path::PathBuf::from("/")), "unknown"),
        ];
        for (source, name) in cases {
            assert_eq!(module_name(&source), name, "{source:?}");
        }
    }
}
