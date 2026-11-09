use crate::kir::{
    Command, CommandKind, Documentation, Documented, DocumentedStore, ExprDef, ExprId, ExprStore,
    Expression, Named, NamedStore, Node, PrettyIn, Program, Scope, Type, TypeDef, TypeId,
    TypeStore,
};
use crate::location::{SourceId, Span};
use pp::pretty::*;
use std::fmt;
use std::ops::Index;
use std::path::Path;

// ============================================================================
// Module Identifiers
// ============================================================================

/// identifier of a module, given by the resolution: its index among the
/// modules of the program
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleId(pub(super) usize);

impl fmt::Display for ModuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ============================================================================
// Parent
// ============================================================================

/// where a module is: for now the program, every module is at its root (the
/// projects, v0.3, will put modules in modules)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parent {
    Program,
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
    parent: Parent,
    /// the first `(** … *)` of the module, followed by a blank line; empty
    /// when there is none
    doc: Documentation,
    /// indexed by the `item` of an `ExprId`
    exprs: Vec<ExprDef>,
    /// indexed by the `item` of a `TypeId`
    types: Vec<TypeDef>,
    /// private: a `Define` is of a definition of the module
    commands: Vec<Command>,
    /// built, no longer changed by its store (`ModuleStore::define_module`)
    pub(super) defined: bool,
}

impl Module {
    /// the module `id` of `source`, at the root, without documentation,
    /// definitions nor commands
    pub(super) fn new(id: ModuleId, source: SourceId) -> Self {
        Module {
            id,
            name: module_name(&source),
            source,
            parent: Parent::Program,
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

    /// where it is
    pub fn parent(&self) -> Parent {
        self.parent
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

    /// built: every declaration defined or left out, no longer changed
    pub fn is_defined(&self) -> bool {
        self.defined
    }

    /// its expression definitions, in the order of their ids
    pub fn exprs(&self) -> &[ExprDef] {
        &self.exprs
    }

    /// its type definitions, in the order of their ids
    pub fn types(&self) -> &[TypeDef] {
        &self.types
    }

    /// a command: a definition after its documentation
    fn pretty_command<'a>(
        &'a self,
        cmd: &'a Command,
        program: &'a Program,
        theme: &Theme,
    ) -> Doc<'a> {
        let (doc, keyword, body) = match cmd.kind() {
            CommandKind::DefineExpr(id) => {
                let def = &self[*id];
                let doc = documentation(def.doc(), theme);
                (doc, "Definition", def.pretty_in(program, theme))
            }
            CommandKind::DefineType(id) => {
                let def = &self[*id];
                let doc = documentation(def.doc(), theme);
                (doc, "Type", def.pretty_in(program, theme))
            }
            CommandKind::Eval(expr) => (Doc::nil(), "Eval", expr.pretty_in(program, theme)),
            CommandKind::TypeOf(expr) => (Doc::nil(), "TypeOf", expr.pretty_in(program, theme)),
            CommandKind::HelpType(var) => {
                let name = theme.ty_var(&program.reference(var.value));
                (Doc::nil(), "Help", name)
            }
            CommandKind::HelpExpr(var) => {
                let name = theme.expr_var(&program.reference(var.value));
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
fn documentation<'a>(doc: &'a Documentation, theme: &Theme) -> Doc<'a> {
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

/// the commands; the uses are named from `program`
impl PrettyIn for Module {
    fn pretty_in<'a>(&'a self, program: &'a Program, theme: &Theme) -> Doc<'a> {
        Doc::intersperse(
            self.commands
                .iter()
                .map(|cmd| self.pretty_command(cmd, program, theme)),
            Doc::hardline(),
        )
    }
}

/// its expression definitions, in the order of their declarations
impl ExprStore for Module {
    fn declare_expr(&mut self, name: Node<String>, span: Span) -> ExprId {
        let id = ExprId {
            parent: self.id,
            item: self.exprs.len(),
        };
        self.exprs.push(ExprDef::new(id, name, span));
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
fn module_name(source: &SourceId) -> String {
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

// ============================================================================
// Module Store
// ============================================================================

/// where the modules are made: a module is declared (its id, its name),
/// built (its definitions and commands, `building`), then defined once each
/// of its declarations is defined or left out. While it is built, its
/// definitions are already in the scope of the program
pub trait ModuleStore {
    /// declare the module of `source`, after the others, at the root; its id
    /// is valid at once; panics if a module of the same name is already
    /// declared
    fn declare_module(&mut self, source: SourceId) -> ModuleId;

    /// the declared module `id`, to build; panics if it is already defined
    fn building(&mut self, id: ModuleId) -> &mut Module;

    /// the declared module `id` is built: panics if a declaration of it is
    /// neither defined nor left out, or if it is already defined
    fn define_module(&mut self, id: ModuleId);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::{AnyScope, In, ModuleStore};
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

    #[test]
    fn help_on_a_type_shows_a_type() {
        let mut program = Program::default();
        let id = program.declare_module(SourceId::File("m".into()));
        let m = program.building(id);
        let t = left_out_type(m, "T");
        m.command(Command::help_type(&AnyScope, node(t)));
        program.define_module(id);
        let theme = Theme::colored();
        let shown = In {
            value: program.module(ModuleId(0)),
            program: &program,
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
            (
                m.name(),
                m.name_of(ModuleId(1)),
                m.parent(),
                m.doc().is_empty()
            ),
            ("b", "b", Parent::Program, true)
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
