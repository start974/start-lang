//! Diagnostics of a document: every pass on its text; errors become *error*
//! diagnostics, the outputs of `Eval`, `TypeOf` and `Help` *information*
//! diagnostics at their place.

use super::{Error, backend::Backend, document::Document, position_memo::PositionMemo};
use crate::utils::{CommandOutput, evaluate, kind_of, outputs};
use diagnostic::printer::{ErrorPrinter as _, Part, Plain};
use ir::location::{SourceId, Span};
use ir::tir::printer::{Plain as IrPlain, Pretty, Printer as _};
use pass::execution::Vm;
use pass::inference::{Env, Inferring as _};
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
    let kind = match kind_of(std::path::Path::new(url.path())) {
        Ok(kind) => kind,
        Err(err) => {
            return (
                vec![error(&mut memo, url, &Error::from(err))],
                Document::default(),
            );
        }
    };
    // lexing
    let tokens = (content)
        .lex(SourceId::Url(url.to_string()), kind)
        .map_errors(Error::from);
    // parsing
    let (pir, parsing) = tokens.and_then(|tokens| tokens.parse()).into_pair();
    // lowering: sir; kir even with errors, for the hovers
    let (sir, lowering) = pir.lower().map_errors(Error::from).into_pair();
    // resolution
    let (kir, resolving) = (sir.resolve(&resolution::Env::default()))
        .map_errors(Error::from)
        .into_pair();
    // inference
    let kir = kir.infer(&Env::default());
    // the errors of the first pass that fails only: no cascade
    let errs = [parsing, lowering, resolving]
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
    let compiled = evaluate(tir, &mut Vm::default());
    let diagnostics = outputs(&compiled)
        .filter_map(|output| match output {
            CommandOutput::Defined => None,
            CommandOutput::Value(value, span) => Some(info(&mut memo, span, value)),
            CommandOutput::Type(ty, span) => Some(info(&mut memo, span, ty)),
            CommandOutput::HelpExpr(help, span) => Some(info(&mut memo, span, &help)),
            CommandOutput::HelpType(help, span) => Some(info(&mut memo, span, &help)),
        })
        .collect();
    (diagnostics, document)
}

/// information diagnostic: `doc` at `span`
fn info<P>(position_memo: &mut PositionMemo, span: Span, doc: &P) -> Diagnostic
where
    P: Pretty,
{
    Diagnostic {
        range: position_memo.range(&span),
        message: IrPlain.string_of(doc),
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
        code: Some(NumberOrString::Number(err.code())),
        source: Some(Backend::name().to_string()),
        ..Diagnostic::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the codes of the diagnostics of `content`, a document at `url`
    fn codes(url: &str, content: &str) -> Vec<Option<NumberOrString>> {
        let url = Url::parse(url).unwrap();
        let (diagnostics, _) = diagnostics(&url, content.to_string());
        diagnostics.into_iter().map(|d| d.code).collect()
    }

    #[test]
    fn a_document_of_code_resolved_as_code() {
        let code = |n| Some(NumberOrString::Number(n));
        let scod = "file:///m.scod";
        assert_eq!(codes(scod, "def a := 1.\n#eval a."), [code(401)]);
        assert_eq!(codes(scod, "def a := 1.\ndef a := 2."), [code(504)]);
        // a sandbox has commands, and shadows
        let snbx = "file:///m.snbx";
        let commands = codes(snbx, "def a := 1.\n#eval a.");
        assert!(!commands.contains(&code(401)), "{commands:?}");
        assert!(codes(snbx, "def a := 1.\ndef a := 2.").is_empty());
    }

    #[test]
    fn a_document_without_a_kind_only_its_extension_in_error() {
        let url = Url::parse("file:///dir/m.st").unwrap();
        let (diagnostics, _) = diagnostics(&url, "#eval x.".to_string());
        let codes: Vec<_> = diagnostics.iter().map(|d| d.code.clone()).collect();
        assert_eq!(codes, [Some(NumberOrString::Number(102))]);
        assert!(
            diagnostics[0].message.contains("/dir/m.st"),
            "{}",
            diagnostics[0].message
        );
    }
}
