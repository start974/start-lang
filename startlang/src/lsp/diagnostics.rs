//! Diagnostics of a document: every pass on its text; errors become *error*
//! diagnostics, the outputs of `Eval`, `TypeOf` and `Help` *information*
//! diagnostics at their place.

use super::{Error, backend::Backend, document::Document, position_memo::PositionMemo};
use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
use ir::location::{SourceId, Span, Spanned as _};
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
    Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, Location, NumberOrString, Url,
};

/// diagnostics of the document `url` whose text is `content`, and its
/// hovers, from the last pass that works: `tir`, else `kir`
pub fn diagnostics(url: &Url, content: String) -> (Vec<Diagnostic>, Document) {
    let mut memo = PositionMemo::new(content.clone());
    let errors = |memo: &mut PositionMemo, errs: Vec<Error>| -> Vec<_> {
        errs.iter().map(|err| error(memo, url, err)).collect()
    };
    let path = std::path::Path::new(url.path());
    let kind = match common::kind_of(path) {
        Ok(kind) => kind,
        Err(err) => {
            let err = Error::from(common::Error::from(err));
            return (vec![error(&mut memo, url, &err)], Document::default());
        }
    };
    // lexing
    let tokens = (content)
        .lex(SourceId::Url(url.to_string()), kind)
        .map_errors(Error::from);
    // parsing
    let (pir, parsing): (_, Vec<_>) = tokens.and_then(|tokens| tokens.parse()).into();
    // lowering: sir; kir even with errors, for the hovers
    let (sir, lowering): (_, Vec<_>) = pir.lower().map_errors(Error::from).into();
    // resolution
    let (kir, resolving): (_, Vec<_>) = (sir.resolve(&resolution::Env::default()))
        .map_errors(Error::from)
        .into();
    // inference
    let (kir, inferring): (_, Vec<_>) = (kir.infer(&Env::default())).map_errors(Error::from).into();
    // the errors of the first pass that fails only: no cascade
    let errs = [parsing, lowering, resolving, inferring]
        .into_iter()
        .find(|errs| !errs.is_empty())
        .unwrap_or_default();
    if !errs.is_empty() {
        return (errors(&mut memo, errs), Document::of_kir(&kir, &mut memo));
    }
    // type checking
    let tir = match kir.type_check(&type_checking::Env::default()) {
        Ok(tir) => tir,
        Err(errs) => {
            let errs = errs.into_iter().map(Error::from).collect();
            return (errors(&mut memo, errs), Document::of_kir(&kir, &mut memo));
        }
    };
    let document = Document::of_tir(&tir, &mut memo);
    // codegen
    let lir = tir.generate();
    // execution
    let values = lir.execute(&mut Vm::default());
    // what each command shows, at its place
    let diagnostics = (tir.commands().iter())
        .filter_map(|cmd| match cmd {
            tir::Command::DefineExpr(_) | tir::Command::DefineType(_) => None,
            tir::Command::Eval(id) => {
                Some(info(&mut memo, tir[*id].body().span(), values.get(*id)))
            }
            tir::Command::TypeOf(id) => {
                Some(info(&mut memo, tir[*id].body().span(), &tir[*id].ty()))
            }
            tir::Command::HelpExpr(var) => {
                let help = ExprHelp::from_tir(&tir[var.value], &tir);
                Some(info(&mut memo, var.span, &help))
            }
            tir::Command::HelpType(var) => {
                let help = TypeHelp::from_tir(&tir[var.value], &tir);
                Some(info(&mut memo, var.span, &help))
            }
        })
        .collect();
    (diagnostics, document)
}

/// information diagnostic: `doc` at `span`
fn info<P>(position_memo: &mut PositionMemo, span: Span, doc: &P) -> Diagnostic
where
    P: Pretty<IrPlain>,
{
    Diagnostic {
        range: position_memo.range(&span),
        message: IR_PLAIN.string_of(doc),
        severity: Some(DiagnosticSeverity::INFORMATION),
        source: Some(Backend::name().to_string()),
        ..Diagnostic::default()
    }
}

fn error<D>(position_memo: &mut PositionMemo, url: &Url, err: &D) -> Diagnostic
where
    D: diagnostic::Diagnostic,
{
    let printer = Plain::default();
    let range = position_memo.range(&err.span());
    let text = err.text();
    let message = match text.is_nil() {
        true => printer.message(&err.title(), Part::Text),
        false => printer.message(&text, Part::Text),
    };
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
    let related_information: Vec<_> = named
        .chain(help)
        .map(|message| DiagnosticRelatedInformation {
            location: Location {
                uri: url.clone(),
                range,
            },
            message,
        })
        .collect();
    let related_information = (!related_information.is_empty()).then_some(related_information);
    Diagnostic {
        range,
        message,
        related_information,
        severity: Some(DiagnosticSeverity::ERROR),
        code: Some(NumberOrString::String(err.name())),
        source: Some(Backend::name().to_string()),
        ..Diagnostic::default()
    }
}
