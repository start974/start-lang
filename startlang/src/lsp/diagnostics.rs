//! Diagnostics of a document: every pass on its text; errors become *error*
//! diagnostics, the outputs of `Eval`, `TypeOf` and `Help` *information*
//! diagnostics at their place.

use super::{Error, backend::Backend, document::Document, position_memo::PositionMemo};
use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
use ir::kir;
use ir::location::{FileKind, SourceId, Span, Spanned as _};
use ir::tir::printer::{PLAIN as IR_PLAIN, Plain as IrPlain, Pretty, Printer as _};
use ir::tir::{self, Typed as _};
use ir::value::{ExprHelp, TypeHelp};
use pass::codegen::Generating as _;
use pass::common;
use pass::execution::{Executing as _, Vm};
use pass::inference::{Env, Infer as _};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, Resolving as _};
use pass::type_checking::{self, TypeChecking as _};
use tower_lsp::lsp_types::{
    Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, Location, NumberOrString, Range,
    Url,
};

// ============================================================================
// Diagnostics
// ============================================================================

/// diagnostics of the document `url` whose text is `content`, and its
/// hovers, from the last pass that works: `tir`, else `kir`
pub fn diagnostics(url: &Url, content: String) -> (Vec<Diagnostic>, Document) {
    let mut memo = PositionMemo::new(content.clone());
    let kind = match common::kind_of(std::path::Path::new(url.path())) {
        Ok(kind) => kind,
        Err(err) => {
            let err = Error::from(common::Error::from(err));
            return (vec![error(&mut memo, url, &err)], Document::default());
        }
    };
    let (kir, mut errs) = front(url, &content, kind);
    // type checking, if no pass before it failed
    if errs.is_empty() {
        match kir.type_check(&type_checking::Env::default()) {
            Ok(tir) => return outputs(&tir, &mut memo),
            Err(type_errs) => errs = type_errs.into_iter().map(Error::from).collect(),
        }
    }
    let diagnostics = errs.iter().map(|err| error(&mut memo, url, err)).collect();
    (diagnostics, Document::of_kir(&kir, &mut memo))
}

/// `content`, of the kind `kind`, up to the inference: its `kir`, even with
/// errors, for the hovers; and the errors of the first pass that fails only: no
/// cascade
fn front(url: &Url, content: &str, kind: FileKind) -> (kir::Module, Vec<Error>) {
    let tokens = (content)
        .lex(SourceId::Url(url.to_string()), kind)
        .map_errors(Error::from);
    let (pir, parsing): (_, Vec<_>) = tokens.and_then(|tokens| tokens.parse()).into();
    let (sir, lowering): (_, Vec<_>) = pir.lower().map_errors(Error::from).into();
    let (kir, resolving): (_, Vec<_>) = (sir.resolve(&resolution::Env::default()))
        .map_errors(Error::from)
        .into();
    let (kir, inferring): (_, Vec<_>) = (kir.infer(&Env::default())).map_errors(Error::from).into();
    let errs = [parsing, lowering, resolving, inferring]
        .into_iter()
        .find(|errs| !errs.is_empty())
        .unwrap_or_default();
    (kir, errs)
}

/// the module `tir` run: what each command shows, at its place, and the
/// hovers of its names
fn outputs(tir: &tir::Module, memo: &mut PositionMemo) -> (Vec<Diagnostic>, Document) {
    let document = Document::of_tir(tir, memo);
    let values = tir.generate().execute(&mut Vm::default());
    let diagnostics = (tir.commands().iter())
        .filter_map(|cmd| match cmd {
            tir::Command::DefineExpr(_) | tir::Command::DefineType(_) => None,
            tir::Command::Eval(id) => Some(info(memo, tir[*id].body().span(), values.get(*id))),
            tir::Command::TypeOf(id) => Some(info(memo, tir[*id].body().span(), &tir[*id].ty())),
            tir::Command::HelpExpr(var) => {
                let help = ExprHelp::from_tir(&tir[var.value], tir);
                Some(info(memo, var.span, &help))
            }
            tir::Command::HelpType(var) => {
                let help = TypeHelp::from_tir(&tir[var.value], tir);
                Some(info(memo, var.span, &help))
            }
        })
        .collect();
    (diagnostics, document)
}

// ============================================================================
// One diagnostic
// ============================================================================

/// a diagnostic of the server, `message` at `range`
fn diagnostic(range: Range, message: String, severity: DiagnosticSeverity) -> Diagnostic {
    Diagnostic {
        range,
        message,
        severity: Some(severity),
        source: Some(Backend::name().to_string()),
        ..Diagnostic::default()
    }
}

/// information diagnostic: `doc` at `span`
fn info<P>(position_memo: &mut PositionMemo, span: Span, doc: &P) -> Diagnostic
where
    P: Pretty<IrPlain>,
{
    let range = position_memo.range(&span);
    diagnostic(
        range,
        IR_PLAIN.string_of(doc),
        DiagnosticSeverity::INFORMATION,
    )
}

/// error diagnostic: what `err` says under its span, the rest (expected,
/// found, recovery, help) as related information at the same place
fn error<D>(position_memo: &mut PositionMemo, url: &Url, err: &D) -> Diagnostic
where
    D: diagnostic::Diagnostic,
{
    let printer = Plain::default();
    let range = position_memo.range(&err.span());
    let text = err.text();
    let text = if text.is_nil() { err.title() } else { text };
    let named = [
        ("Expected", err.expected()),
        ("Found", err.found()),
        ("Recovery", err.recovery()),
    ]
    .into_iter()
    .filter(|(_, message)| !message.is_nil())
    .map(|(name, message)| format!("{name}: {}", printer.message(&message, Part::Note)));
    let help = err.help();
    let help = (!help.is_nil()).then(|| printer.message(&help, Part::Note));
    let related: Vec<_> = named
        .chain(help)
        .map(|message| DiagnosticRelatedInformation {
            location: Location {
                uri: url.clone(),
                range,
            },
            message,
        })
        .collect();
    Diagnostic {
        related_information: (!related.is_empty()).then_some(related),
        code: Some(NumberOrString::String(err.name())),
        ..diagnostic(
            range,
            printer.message(&text, Part::Text),
            DiagnosticSeverity::ERROR,
        )
    }
}
