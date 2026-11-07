use crate::kir::{
    Command, CommandKind, DefId, Documentation, ExprDef, ExprId, ExprStore, Expression, Node,
    PrettyIn, Program, Type, TypeDef, TypeId, TypeStore,
};
use crate::location::Span;
use pp::pretty::*;
use std::fmt;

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
    name: String,
    parent: Parent,
    /// the first `(** … *)` of the module, followed by a blank line
    doc: Option<Documentation>,
    /// indexed by the `item` of an `ExprId`
    exprs: Vec<ExprDef>,
    /// indexed by the `item` of a `TypeId`
    types: Vec<TypeDef>,
    /// private: a `Define` is of a definition of the module
    commands: Vec<Command>,
}

impl Module {
    /// the module `id` named `name`, at the root, without documentation,
    /// definitions nor commands
    pub(super) fn new(id: ModuleId, name: impl Into<String>) -> Self {
        Module {
            id,
            name: name.into(),
            parent: Parent::Program,
            doc: None,
            exprs: Vec::new(),
            types: Vec::new(),
            commands: Vec::new(),
        }
    }

    /// its id
    pub fn id(&self) -> ModuleId {
        self.id
    }

    /// its name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// where it is
    pub fn parent(&self) -> Parent {
        self.parent
    }

    /// its documentation
    pub fn doc(&self) -> Option<&Documentation> {
        self.doc.as_ref()
    }

    /// documented by `doc`
    pub fn with_doc(mut self, doc: Documentation) -> Self {
        self.set_doc(doc);
        self
    }

    /// documented by `doc`
    pub fn set_doc(&mut self, doc: Documentation) {
        self.doc = Some(doc);
    }

    /// its commands, in source order
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// add `cmd` after the other commands
    pub fn command(&mut self, cmd: Command) {
        if let CommandKind::Define(id) = cmd.kind {
            // panics if `id` is not a definition of this module
            self.def_name(id);
        }
        self.commands.push(cmd);
    }

    /// the expression definition `id`, of this module
    pub fn expr(&self, id: ExprId) -> &ExprDef {
        assert_eq!(id.parent, self.id, "an id of this module");
        &self.exprs[id.item]
    }

    /// the type definition `id`, of this module
    pub fn ty(&self, id: TypeId) -> &TypeDef {
        assert_eq!(id.parent, self.id, "an id of this module");
        &self.types[id.item]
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

    /// its expression definitions, in the order of their ids
    pub fn exprs(&self) -> &[ExprDef] {
        &self.exprs
    }

    /// its type definitions, in the order of their ids
    pub fn types(&self) -> &[TypeDef] {
        &self.types
    }

    /// the defined name of `id`, of this module, and its span
    pub fn def_name(&self, id: DefId) -> &Node<String> {
        match id {
            DefId::Expr(id) => self.expr(id).name(),
            DefId::Type(id) => self.ty(id).name(),
        }
    }

    /// a command: a definition after its documentation
    fn pretty_command<'a>(
        &'a self,
        cmd: &'a Command,
        program: &'a Program,
        theme: &Theme,
    ) -> Doc<'a> {
        let (doc, keyword, body) = match &cmd.kind {
            CommandKind::Define(DefId::Expr(id)) => {
                let def = self.expr(*id);
                let doc = documentation(def.doc(), theme);
                (doc, "Definition", def.pretty_in(program, theme))
            }
            CommandKind::Define(DefId::Type(id)) => {
                let def = self.ty(*id);
                let doc = documentation(def.doc(), theme);
                (doc, "Type", def.pretty_in(program, theme))
            }
            CommandKind::Eval(expr) => (Doc::nil(), "Eval", expr.pretty_in(program, theme)),
            CommandKind::TypeOf(expr) => (Doc::nil(), "TypeOf", expr.pretty_in(program, theme)),
            CommandKind::Help(var) => {
                let name = program.reference(var.value);
                let name = match var.value {
                    DefId::Expr(_) => theme.expr_var(&name),
                    DefId::Type(_) => theme.ty_var(&name),
                };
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

/// `(** doc *)` and a new line, if there is a `doc`
fn documentation<'a>(doc: Option<&'a Documentation>, theme: &Theme) -> Doc<'a> {
    match doc {
        Some(doc) => theme
            .documentation(&"(**")
            .append(Doc::space())
            .append(doc.pretty(theme))
            .append(Doc::space())
            .append(theme.documentation(&"*)"))
            .append(Doc::hardline()),
        None => Doc::nil(),
    }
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

    fn document_expr(&mut self, id: ExprId, doc: Documentation) {
        self.expr_mut(id).set_doc(doc);
    }

    fn type_expr(&mut self, id: ExprId, ty: Type) {
        self.expr_mut(id).set_ty(ty);
    }

    fn define_expr(&mut self, id: ExprId, body: Expression) {
        self.expr_mut(id).define(body);
    }

    fn leave_out_expr(&mut self, id: ExprId) {
        self.expr_mut(id).leave_out();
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

    fn document_type(&mut self, id: TypeId, doc: Documentation) {
        self.ty_mut(id).set_doc(doc);
    }

    fn define_type(&mut self, id: TypeId, ty: Type) {
        self.ty_mut(id).define(ty);
    }

    fn leave_out_type(&mut self, id: TypeId) {
        self.ty_mut(id).leave_out();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::In;
    use pp::StreamColored;

    fn node<T>(value: T) -> Node<T> {
        Node {
            value,
            span: Span::default(),
        }
    }

    fn module(id: usize) -> Module {
        Module::new(ModuleId(id), "m")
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
        let mut m = module(0);
        let t = left_out_type(&mut m, "T");
        m.command(Command {
            kind: CommandKind::Help(node(t.into())),
            span: Span::default(),
        });
        program.add(m);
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
    fn name_parent_and_doc() {
        let doc: Documentation = vec!["d".to_string()].into();
        let m = Module::new(ModuleId(1), "b");
        assert_eq!(
            (m.name(), m.parent(), m.doc()),
            ("b", Parent::Program, None)
        );
        let mut m = m.with_doc(doc.clone());
        assert_eq!(m.doc(), Some(&doc));
        m.set_doc(vec!["e".to_string()].into());
        assert_ne!(m.doc(), Some(&doc));
    }

    #[test]
    fn definitions_in_the_order_of_their_ids() {
        let mut m = module(0);
        let t = left_out_type(&mut m, "T");
        let a = m.declare_expr(node("a".to_string()), Span::default());
        let b = m.declare_expr(node("b".to_string()), Span::default());
        let ids: Vec<_> = m.exprs().iter().map(ExprDef::id).collect();
        assert_eq!((ids, m.types()[0].id()), (vec![a, b], t));
        assert_eq!(m.def_name(b.into()).value, "b");
    }

    #[test]
    #[should_panic(expected = "an id of this module")]
    fn an_id_of_another_module() {
        let mut other = module(1);
        let t = left_out_type(&mut other, "T");
        module(0).ty(t);
    }

    #[test]
    #[should_panic(expected = "an id of this module")]
    fn a_define_of_another_module() {
        let mut other = module(1);
        let t = left_out_type(&mut other, "T");
        module(0).command(Command {
            kind: CommandKind::Define(t.into()),
            span: Span::default(),
        });
    }
}
