//! What a hover shows in a document: each name (of a definition, a use, a
//! `Help`) with the help of its definition, from the last pass that works:
//! `tir` once checked, else `kir`, inferred, even with errors.

use super::position_memo::PositionMemo;
use ir::location::{Span, Spanned as _};
use ir::{kir, tir};
use pp::{Pretty, Theme};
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
        let expr = |id| {
            help(&tir::ExprHelp {
                def: &tir[id],
                names: tir,
            })
        };
        let ty = |id| {
            help(&tir::TypeHelp {
                def: &tir[id],
                names: tir,
            })
        };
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
            hovers.push((def.name_span(), ty(def.id())));
            if let tir::TypeAnnotation::Variable(var) = def.ty() {
                hovers.push((var.span, ty(var.value)));
            }
        }
        for cmd in tir.commands() {
            match cmd {
                tir::Command::HelpExpr(var) => hovers.push((var.span, expr(var.value))),
                tir::Command::HelpType(var) => hovers.push((var.span, ty(var.value))),
                _ => {}
            }
        }
        Self::new(hovers, memo)
    }

    /// the names of `kir`, as `of_tir`: the types as written or inferred
    pub fn of_kir(kir: &kir::Module, memo: &mut PositionMemo) -> Self {
        let expr = |id| {
            help(&kir::ExprHelp {
                def: &kir[id],
                names: kir,
            })
        };
        let ty = |id| {
            help(&kir::TypeHelp {
                def: &kir[id],
                names: kir,
            })
        };
        let mut hovers = Vec::new();
        // the uses of a type, of an expression
        fn of_type(t: &kir::Type, uses: &mut Vec<(Span, kir::DefId)>) {
            if let kir::TypeKind::Variable(var) = t.kind() {
                uses.push((var.span, kir::DefId::Type(var.value)));
            }
        }
        fn of_expr(e: &kir::Expression, uses: &mut Vec<(Span, kir::DefId)>) {
            match e.kind() {
                kir::ExpressionKind::Variable(var) => {
                    uses.push((var.span, kir::DefId::Expr(var.value)));
                }
                kir::ExpressionKind::Typed { expr, ty } => {
                    of_expr(expr, uses);
                    of_type(ty, uses);
                }
                kir::ExpressionKind::Constant(_) | kir::ExpressionKind::Error(_) => {}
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
            if let Some(body) = def.body() {
                of_expr(body, &mut uses);
            }
        }
        for def in kir.types() {
            uses.push((def.span(), kir::DefId::Type(def.id())));
            if let Some(t) = def.ty() {
                of_type(t, &mut uses);
            }
        }
        for cmd in kir.commands() {
            match cmd.kind() {
                kir::CommandKind::HelpExpr(var) => {
                    uses.push((var.span, kir::DefId::Expr(var.value)));
                }
                kir::CommandKind::HelpType(var) => {
                    uses.push((var.span, kir::DefId::Type(var.value)));
                }
                _ => {}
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
fn help(help: &impl Pretty) -> String {
    help.make_string(&Theme::default())
}

#[cfg(test)]
mod tests {
    use super::super::diagnostics::diagnostics;
    use tower_lsp::lsp_types::{HoverContents, MarkedString, Position, Url};

    /// the hover at `line`, `character` of `text`
    fn hover(text: &str, line: u32, character: u32) -> Option<String> {
        let url = Url::parse("file:///m.st").unwrap();
        let (_, document) = diagnostics(&url, text.to_string());
        let hover = document.hover(Position { line, character })?;
        match hover.contents {
            HoverContents::Scalar(MarkedString::LanguageString(code)) => Some(code.value),
            other => panic!("a code: {other:?}"),
        }
    }

    const SOURCE: &str = "Type N := nat.\n(** the answer *)\nDef a : N := 42.\nEval a.\nHelp N.";

    #[test]
    fn the_help_of_each_name() {
        // the definition, a use, a type as written, a `Help`
        assert_eq!(hover(SOURCE, 2, 4).as_deref(), Some("a : N\n  the answer"));
        assert_eq!(hover(SOURCE, 3, 5).as_deref(), Some("a : N\n  the answer"));
        assert_eq!(hover(SOURCE, 2, 8).as_deref(), Some("N := nat"));
        assert_eq!(hover(SOURCE, 4, 5).as_deref(), Some("N := nat"));
        // no name there
        assert_eq!(hover(SOURCE, 2, 14), None);
    }

    #[test]
    fn from_the_kir_when_the_checking_fails() {
        // `b : char := a`: a type error, the types still inferred
        let text = "Def a := 1.\nDef b : char := a.";
        assert_eq!(hover(text, 1, 16).as_deref(), Some("a : nat"));
        assert_eq!(hover(text, 1, 4).as_deref(), Some("b : char"));
    }

    #[test]
    fn from_the_kir_with_an_error_of_the_resolution() {
        let text = "Def a := 1.\nEval a.\nEval nope.";
        assert_eq!(hover(text, 1, 5).as_deref(), Some("a : nat"));
    }
}
