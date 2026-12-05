//! A module: the definitions and the commands of a file, resolved.

use crate::kir::printer::{Pretty, doc_of};
use crate::kir::{
    Command, DefId, Documentation, Documented, DocumentedStore, ExprDef, ExprId, ExprStore,
    Expression, Name, Named, NamedStore, Names, Scope, Type, TypeDef, TypeId, TypeStore,
};
use crate::location::SourceId;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDecimal,
    AnnotateDefinitionVariable, AnnotateDocumentation, AnnotateError, AnnotateExpressionVariable,
    AnnotateKeyword, AnnotateNumber, AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable,
    DocBuilder,
};
use pretty::RcDoc;
use std::fmt;
use std::ops::Index;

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
// Module
// ============================================================================

/// a module (a file, or an input of the TUI): its definitions, each one at
/// the index of its id, and its commands in source order (a definition is
/// there as its place in the order, `Define`)
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    /// private: the ids of its definitions hold it
    id: ModuleId,
    /// where it comes from
    source: SourceId,
    /// the first `(** … *)` of the module, followed by a blank line; empty
    /// when there is none
    doc: Documentation,
    /// indexed by the `item` of an `ExprId`
    exprs: Vec<ExprDef>,
    /// indexed by the `item` of a `TypeId`
    types: Vec<TypeDef>,
    /// private: a `Define` is of a definition of the module
    commands: Vec<Command>,
    /// the definition `main` of a file of code, if it has one
    main: Option<ExprId>,
    /// built: every declaration defined (`define`)
    defined: bool,
}

impl Module {
    /// the module `id` of `source`, without documentation, definitions nor
    /// commands
    pub fn new(id: ModuleId, source: SourceId) -> Self {
        Module {
            id,
            source,
            doc: Documentation::default(),
            exprs: Vec::new(),
            types: Vec::new(),
            commands: Vec::new(),
            main: None,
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

    /// its name: the one of its source (`SourceId::name`)
    pub fn name(&self) -> String {
        self.source.name()
    }

    /// its commands, in source order
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// add `cmd` after the other commands
    pub fn command(&mut self, cmd: Command) {
        self.commands.push(cmd);
    }

    /// its entry point, `main`, if it has one
    pub fn main(&self) -> Option<ExprId> {
        self.main
    }

    /// `id`, a definition of the module, is its `main`
    pub fn set_main(&mut self, id: ExprId) {
        assert_eq!(id.parent, self.id, "an id of this module");
        self.main = Some(id);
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

    /// built: every declaration defined
    pub fn is_defined(&self) -> bool {
        self.defined
    }

    /// built: panics if a declaration is not defined, or if it is already
    /// defined
    pub fn define(&mut self) {
        assert!(!self.defined, "a module is defined once");
        assert!(
            self.types.iter().all(|def| !def.state.is_pending()),
            "a declared type is defined"
        );
        assert!(
            self.exprs.iter().all(|def| !def.state.is_pending()),
            "a declared expression is defined"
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
                self.expr_deps(e.body(), &mut deps);
            }
            DefId::Type(id) => {
                self.type_deps(self[id].ty(), &mut deps);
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
        match expr {
            Expression::Literal(_) | Expression::Error(_) => {}
            Expression::Variable(var) => self.dep(DefId::Expr(var.value), deps),
            Expression::Typed { expr, ty } => {
                self.expr_deps(expr, deps);
                self.type_deps(ty, deps);
            }
        }
    }

    /// the uses of `ty`, added to `deps`
    fn type_deps(&self, ty: &Type, deps: &mut Vec<DefId>) {
        match ty {
            Type::Builtin(_) | Type::Error(_) => {}
            Type::Variable(var) => self.dep(DefId::Type(var.value), deps),
        }
    }
}

/// its expression definitions, in the order of their declarations
impl ExprStore for Module {
    fn declare_expr(&mut self, name: impl Into<Name>) -> ExprId {
        let id = ExprId {
            parent: self.id,
            item: self.exprs.len(),
        };
        self.exprs.push(ExprDef::new(id, name.into()));
        id
    }

    fn type_expr(&mut self, id: ExprId, ty: Type) {
        self.expr_mut(id).set_ty(ty);
    }

    fn define_expr(&mut self, id: ExprId, body: Expression) {
        self.expr_mut(id).state.define(body);
    }

    fn redefine_expr(&mut self, id: ExprId, body: Expression) {
        self.expr_mut(id).state.redefine(body);
    }
}

/// its type definitions, in the order of their declarations
impl TypeStore for Module {
    fn declare_type(&mut self, name: impl Into<Name>) -> TypeId {
        let name = name.into();
        assert!(name.source().is_some(), "a type has a written name");
        let id = TypeId {
            parent: self.id,
            item: self.types.len(),
        };
        self.types.push(TypeDef::new(id, name));
        id
    }

    fn define_type(&mut self, id: TypeId, ty: Type) {
        self.ty_mut(id).state.define(ty);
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
// Printing
// ============================================================================

/// its header, then its sections `types`, `expressions`, `commands`, a blank
/// line between them
impl<'n, Program, Builder> Pretty<Builder, &'n Program> for Module
where
    Program: Names + ?Sized + 'n,
    Builder: DocBuilder<&'n Program>,
    for<'x> RcDoc<'x, Builder::Annot>: AnnotateKeyword<'x, Builder::Annot>
        + AnnotateDefinitionVariable<'x, Builder::Annot>
        + AnnotateComment<'x, Builder::Annot>
        + AnnotateDocumentation<'x, Builder::Annot>
        + AnnotateSymbol<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateError<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>,
{
    fn pretty(&self, b: &Builder) -> RcDoc<'_, Builder::Annot> {
        let header = RcDoc::text("module")
            .annotate_keyword()
            .append(Builder::space())
            .append(
                RcDoc::text(format!("{}@{}", self.name(), self.id()))
                    .annotate_definition_variable(),
            );
        let header = match doc_of(b, self) {
            Some(doc) => header.append(Builder::hardline()).append(doc),
            None => header,
        };
        let sections = [
            self.types().iter().map(|def| def.pretty(b)).fold(
                RcDoc::text("(* --- types --- *)").annotate_comment(),
                |doc, item| doc.append(Builder::hardline()).append(item),
            ),
            self.exprs().iter().map(|def| def.pretty(b)).fold(
                RcDoc::text("(* --- expressions --- *)").annotate_comment(),
                |doc, item| doc.append(Builder::hardline()).append(item),
            ),
            self.commands().iter().map(|cmd| cmd.pretty(b)).fold(
                RcDoc::text("(* --- commands --- *)").annotate_comment(),
                |doc, item| doc.append(Builder::hardline()).append(item),
            ),
        ];
        sections.into_iter().fold(header, |doc, section| {
            doc.append(Builder::hardline())
                .append(Builder::hardline())
                .append(section)
        })
    }
}
