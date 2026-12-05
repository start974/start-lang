//! What a hover shows in a document: each name (of a definition, a use, a
//! `Help`) with the help of its definition, from the last pass that works:
//! `tir` once checked, else `kir`, inferred, even with errors.

use super::position_memo::PositionMemo;
use ir::location::{Span, Spanned as _};
use ir::printer::Plain;
use ir::tir::printer::{Pretty, Printer as _};
use ir::value::{ExprHelp, TypeHelp};
use ir::{kir, tir};
use tower_lsp::lsp_types::{Hover, HoverContents, MarkedString, Position, Range};

// ============================================================================
// Document
// ============================================================================

/// the hovers of a document, each name with the help of its definition
#[derive(Debug, Default)]
pub struct Document {
    /// sorted by start; a name is on one line
    hovers: Vec<(Range, String)>,
}

impl Document {
    /// the names of `tir`, each one with the help of its definition
    pub fn of_tir(tir: &tir::Module, memo: &mut PositionMemo) -> Self {
        Self::new(
            tir_names(tir),
            |id| help::<tir::printer::Ann, _>(&ExprHelp::from_tir(&tir[id], tir)),
            |id| help::<tir::printer::Ann, _>(&TypeHelp::from_tir(&tir[id], tir)),
            memo,
        )
    }

    /// the names of `kir`, as `of_tir`: the types as written or inferred
    pub fn of_kir(kir: &kir::Module, memo: &mut PositionMemo) -> Self {
        Self::new(
            kir_names(kir),
            |id| help::<kir::printer::Ann, _>(&ExprHelp::from_kir(&kir[id], kir)),
            |id| help::<kir::printer::Ann, _>(&TypeHelp::from_kir(&kir[id], kir)),
            memo,
        )
    }

    /// the `names` at their place, each with the help of its definition
    /// (`expr`, `ty`), sorted
    fn new(
        names: Vec<(Span, kir::DefId)>,
        expr: impl Fn(kir::ExprId) -> String,
        ty: impl Fn(kir::TypeId) -> String,
        memo: &mut PositionMemo,
    ) -> Self {
        let mut hovers: Vec<_> = names
            .into_iter()
            .map(|(span, def)| {
                let text = match def {
                    kir::DefId::Expr(id) => expr(id),
                    kir::DefId::Type(id) => ty(id),
                };
                (memo.range(&span), text)
            })
            .collect();
        hovers.sort_by_key(|(range, _)| (range.start.line, range.start.character));
        Document { hovers }
    }

    /// the help of the name at `position`, if there is one
    pub fn hover(&self, position: Position) -> Option<Hover> {
        let (range, text) = self.hovers.iter().find(|(range, _)| {
            range.start.line == position.line
                && (range.start.character..=range.end.character).contains(&position.character)
        })?;
        Some(Hover {
            contents: HoverContents::Scalar(MarkedString::from_language_code(
                "startlang".to_string(),
                text.clone(),
            )),
            range: Some(*range),
        })
    }
}

// ============================================================================
// Names
// ============================================================================

/// the names of `tir`: each with the definition it stands for
fn tir_names(tir: &tir::Module) -> Vec<(Span, kir::DefId)> {
    let (expr, ty) = (kir::DefId::Expr, kir::DefId::Type);
    let mut names = Vec::new();
    for def in tir.exprs() {
        if def.name_node().source().is_some() {
            names.push((def.name_node().span(), expr(def.id())));
        }
        if let tir::TypeAnnotation::Variable(var) = def.annotation() {
            names.push((var.span, ty(var.value)));
        }
        if let tir::Expression::Variable(var, _) = def.body() {
            names.push((var.span, expr(var.value)));
        }
    }
    for def in tir.types() {
        names.push((def.span(), ty(def.id())));
        if let tir::TypeAnnotation::Variable(var) = def.ty() {
            names.push((var.span, ty(var.value)));
        }
    }
    for cmd in tir.commands() {
        match cmd {
            tir::Command::HelpExpr(var) => names.push((var.span, expr(var.value))),
            tir::Command::HelpType(var) => names.push((var.span, ty(var.value))),
            tir::Command::DefineType(_)
            | tir::Command::DefineExpr(_)
            | tir::Command::Eval(_)
            | tir::Command::TypeOf(_) => {}
        }
    }
    names
}

/// the names of `kir`: each with the definition it stands for; an inferred
/// type keeps the span where it is written: the same help at the same place
fn kir_names(kir: &kir::Module) -> Vec<(Span, kir::DefId)> {
    let (expr, ty) = (kir::DefId::Expr, kir::DefId::Type);
    let mut names = Vec::new();
    for def in kir.exprs() {
        if def.name_node().source().is_some() {
            names.push((def.span(), expr(def.id())));
        }
        if let Some(t) = def.ty() {
            type_names(t, &mut names);
        }
        expr_names(def.body(), &mut names);
    }
    for def in kir.types() {
        names.push((def.span(), ty(def.id())));
        type_names(def.ty(), &mut names);
    }
    for cmd in kir.commands() {
        match cmd.kind() {
            kir::CommandKind::HelpExpr(var) => names.push((var.span, expr(var.value))),
            kir::CommandKind::HelpType(var) => names.push((var.span, ty(var.value))),
            kir::CommandKind::DefineType(_)
            | kir::CommandKind::DefineExpr(_)
            | kir::CommandKind::Eval(_)
            | kir::CommandKind::TypeOf(_)
            | kir::CommandKind::LeftOut(_) => {}
        }
    }
    names
}

/// the use of a type definition in `ty`, if it is one
fn type_names(ty: &kir::Type, names: &mut Vec<(Span, kir::DefId)>) {
    if let kir::Type::Variable(var) = ty {
        names.push((var.span, kir::DefId::Type(var.value)));
    }
}

/// the uses of definitions in `expr`: a variable, the type of a typed expression
fn expr_names(expr: &kir::Expression, names: &mut Vec<(Span, kir::DefId)>) {
    match expr {
        kir::Expression::Variable(var) => names.push((var.span, kir::DefId::Expr(var.value))),
        kir::Expression::Typed { expr, ty } => {
            expr_names(expr, names);
            type_names(ty, names);
        }
        kir::Expression::Literal(_) | kir::Expression::Error(_) => {}
    }
}

// ============================================================================
// Help
// ============================================================================

/// the text of a help, without color
fn help<A, P>(help: &P) -> String
where
    A: Copy + 'static,
    P: Pretty<Plain<A>>,
{
    Plain::new().string_of(help)
}
