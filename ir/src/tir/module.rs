//! A module of `tir`: its definitions, typed, and its commands.

use crate::location::SourceId;
use crate::printer::{
    AnnotateBoolean, AnnotateCharacter, AnnotateComment, AnnotateDecimal,
    AnnotateDefinitionVariable, AnnotateDocumentation, AnnotateExpressionVariable, AnnotateKeyword,
    AnnotateNumber, AnnotateSymbol, AnnotateTypeBuiltin, AnnotateTypeVariable, DocBuilder,
};
use crate::tir::printer::{Pretty, doc_of};
use crate::tir::{
    Command, Documentation, Documented, ExprDef, ExprId, ModuleId, Named, NamedStore, Names, Scope,
    TypeDef, TypeId,
};
use pretty::RcDoc;
use std::ops::Index;

// ============================================================================
// Module
// ============================================================================

/// a typed module (a file, or an input of the TUI), as `kir::Module`: its
/// definitions, each one at the index of its id, and its commands in source
/// order, those of `kir`
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    id: ModuleId,
    /// where it comes from
    source: SourceId,
    /// empty when there is none
    doc: Documentation,
    /// indexed by the `item` of an `ExprId`
    exprs: Vec<ExprDef>,
    /// indexed by the `item` of a `TypeId`
    types: Vec<TypeDef>,
    commands: Vec<Command>,
    /// the definition `main` of a file of code, if it has one
    main: Option<ExprId>,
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
        }
    }

    /// its entry point, `main`, if it has one
    pub fn main(&self) -> Option<ExprId> {
        self.main
    }

    /// `id`, a definition of the module, is its `main`
    pub fn with_main(mut self, id: ExprId) -> Self {
        assert_eq!(id.parent(), self.id, "an id of this module");
        self.main = Some(id);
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

    /// its name: the one of its source (`SourceId::name`)
    pub fn name(&self) -> String {
        self.source.name()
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
        + AnnotateTypeBuiltin<'x, Builder::Annot>
        + AnnotateTypeVariable<'x, Builder::Annot>
        + AnnotateExpressionVariable<'x, Builder::Annot>
        + AnnotateBoolean<'x, Builder::Annot>
        + AnnotateNumber<'x, Builder::Annot>
        + AnnotateDecimal<'x, Builder::Annot>
        + AnnotateCharacter<'x, Builder::Annot>,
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
