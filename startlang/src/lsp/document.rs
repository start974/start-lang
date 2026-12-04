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

/// the hovers of a document, each name with the help of its definition
#[derive(Debug, Default)]
pub struct Document {
    /// sorted by start; a name is on one line
    hovers: Vec<(Range, String)>,
}

impl Document {
    /// the names of `tir`, each one with the help of its definition
    pub fn of_tir(tir: &tir::Module, memo: &mut PositionMemo) -> Self {
        let expr = |id| help::<tir::printer::Ann, _>(&ExprHelp::from_tir(&tir[id], tir));
        let ty = |id| help::<tir::printer::Ann, _>(&TypeHelp::from_tir(&tir[id], tir));
        let mut hovers = Vec::new();
        for def in tir.exprs() {
            if def.name_node().source().is_some() {
                hovers.push((def.name_node().span(), expr(def.id())));
            }
            if let tir::TypeAnnotation::Variable(var) = def.annotation() {
                hovers.push((var.span, ty(var.value)));
            }
            if let tir::Expression::Variable(var, _) = def.body() {
                hovers.push((var.span, expr(var.value)));
            }
        }
        for def in tir.types() {
            hovers.push((def.span(), ty(def.id())));
            if let tir::TypeAnnotation::Variable(var) = def.ty() {
                hovers.push((var.span, ty(var.value)));
            }
        }
        for cmd in tir.commands() {
            match cmd {
                tir::Command::HelpExpr(var) => hovers.push((var.span, expr(var.value))),
                tir::Command::HelpType(var) => hovers.push((var.span, ty(var.value))),
                tir::Command::DefineType(_)
                | tir::Command::DefineExpr(_)
                | tir::Command::Eval(_)
                | tir::Command::TypeOf(_) => {}
            }
        }
        Self::new(hovers, memo)
    }

    /// the names of `kir`, as `of_tir`: the types as written or inferred
    pub fn of_kir(kir: &kir::Module, memo: &mut PositionMemo) -> Self {
        let expr = |id| help::<kir::printer::Ann, _>(&ExprHelp::from_kir(&kir[id], kir));
        let ty = |id| help::<kir::printer::Ann, _>(&TypeHelp::from_kir(&kir[id], kir));
        let mut hovers = Vec::new();
        // the uses of a type, of an expression
        fn of_type(t: &kir::Type, uses: &mut Vec<(Span, kir::DefId)>) {
            if let kir::Type::Variable(var) = t {
                uses.push((var.span, kir::DefId::Type(var.value)));
            }
        }
        fn of_expr(e: &kir::Expression, uses: &mut Vec<(Span, kir::DefId)>) {
            match e {
                kir::Expression::Variable(var) => {
                    uses.push((var.span, kir::DefId::Expr(var.value)));
                }
                kir::Expression::Typed { expr, ty } => {
                    of_expr(expr, uses);
                    of_type(ty, uses);
                }
                kir::Expression::Literal(_) | kir::Expression::Error(_) => {}
            }
        }
        let mut uses = Vec::new();
        for def in kir.exprs() {
            if def.name_node().source().is_some() {
                uses.push((def.span(), kir::DefId::Expr(def.id())));
            }
            // an inferred type keeps the span where it is written: the same
            // help at the same place
            if let Some(t) = def.ty() {
                of_type(t, &mut uses);
            }
            of_expr(def.body(), &mut uses);
        }
        for def in kir.types() {
            uses.push((def.span(), kir::DefId::Type(def.id())));
            of_type(def.ty(), &mut uses);
        }
        for cmd in kir.commands() {
            match cmd.kind() {
                kir::CommandKind::HelpExpr(var) => {
                    uses.push((var.span, kir::DefId::Expr(var.value)));
                }
                kir::CommandKind::HelpType(var) => {
                    uses.push((var.span, kir::DefId::Type(var.value)));
                }
                kir::CommandKind::DefineType(_)
                | kir::CommandKind::DefineExpr(_)
                | kir::CommandKind::Eval(_)
                | kir::CommandKind::TypeOf(_)
                | kir::CommandKind::LeftOut(_) => {}
            }
        }
        for (span, def) in uses {
            let text = match def {
                kir::DefId::Expr(id) => expr(id),
                kir::DefId::Type(id) => ty(id),
            };
            hovers.push((span, text));
        }
        Self::new(hovers, memo)
    }

    /// `hovers` at their place, sorted
    fn new(hovers: Vec<(Span, String)>, memo: &mut PositionMemo) -> Self {
        let mut hovers: Vec<_> = hovers
            .into_iter()
            .map(|(span, text)| (memo.range(&span), text))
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

/// the text of a help, without color
fn help<A, P>(help: &P) -> String
where
    A: Copy + 'static,
    P: Pretty<Plain<A>>,
{
    Plain::new().string_of(help)
}
