//! Diagnostics of a document: every pass on its text; errors become *error*
//! diagnostics, the outputs of `Eval`, `TypeOf` and `Help` *information*
//! diagnostics at their place.

use super::{backend::Backend, document::Document, position_memo::PositionMemo};
use crate::compile::{Compiled, Output, evaluate, outputs};
use errors::{Error, Errors};
use ir::location::{SourceId, Span, Spanned};
use ir::tir;
use pass::codegen::{Codegen, Generating as _};
use pass::execution::{Executing as _, Vm};
use pass::inference::{Env, Inferring as _};
use pass::lexing::Lexing as _;
use pass::lowering::Lowering as _;
use pass::parsing::Parsing as _;
use pass::resolution::{self, Mode, Resolving as _};
use pass::type_checking::{self, TypeChecking as _};
use pp::{MessageTheme, Pretty, Theme};
use tower_lsp::lsp_types::{
    Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, Location, NumberOrString, Url,
};

/// diagnostics of the document `url` whose text is `content`, and its
/// hovers, from the last pass that works: `tir`, else `kir`
pub fn diagnostics(url: &Url, content: String) -> (Vec<Diagnostic>, Document) {
    let mut memo = PositionMemo::new(content.clone());
    let errors = |memo: &mut PositionMemo, errs: Errors| -> Vec<_> {
        errs.into_iter().map(|err| error(memo, url, &err)).collect()
    };
    let (pir, parsing) = content
        // content
        .lex(SourceId::Url(url.to_string()))
        // tokens
        .and_then(|tokens| tokens.parse())
        .into_pair();
    // pir, sir; kir even with errors, for the hovers
    let (kir, resolving) = pir
        .lower()
        .resolve(Mode::Shadowed, &resolution::Env::default())
        .into_pair();
    let kir = kir.infer(&Env::default());
    // the errors of the first pass that fails only: no cascade
    let errs = if parsing.is_empty() {
        resolving
    } else {
        parsing
    };
    if !errs.is_empty() {
        return (errors(&mut memo, errs), Document::of_kir(&kir, &mut memo));
    }
    let tir = match kir.type_check(&type_checking::Env::default()) {
        Ok(tir) => tir,
        Err(errs) => return (errors(&mut memo, errs), Document::of_kir(&kir, &mut memo)),
    };
    let document = Document::of_tir(&tir, &mut memo);
    let diagnostics = match run(tir) {
        Ok(compiled) => outputs(&compiled)
            .filter_map(|output| match output {
                Output::Defined => None,
                Output::Value(value, span) => Some(info(&mut memo, span, &value)),
                Output::Type(ty, span) => Some(info(&mut memo, span, ty)),
                Output::HelpExpr(help, span) => Some(info(&mut memo, span, &help)),
                Output::HelpType(help, span) => Some(info(&mut memo, span, &help)),
            })
            .collect(),
        Err(errs) => errors(&mut memo, errs),
    };
    (diagnostics, document)
}

/// the passes after the type checking on `tir`
fn run(tir: tir::Module) -> Result<Compiled, Errors> {
    let mut codegen = Codegen::default();
    let mut vm = Vm::default();
    tir.generate(&mut codegen)
        // lir
        .and_then(|lir| lir.execute(&mut vm))?;
    let values = evaluate(&codegen, &vm, &tir)?;
    Ok(Compiled { tir, values })
}

/// information diagnostic: `doc` at `span`
fn info(position_memo: &mut PositionMemo, span: Span, doc: &impl Pretty) -> Diagnostic {
    Diagnostic {
        range: position_memo.range(&span),
        message: doc.make_string(&Theme::default()),
        severity: Some(DiagnosticSeverity::INFORMATION),
        source: Some(Backend::name().to_string()),
        ..Diagnostic::default()
    }
}

fn error(position_memo: &mut PositionMemo, url: &Url, err: &Error) -> Diagnostic {
    let theme = MessageTheme::default();
    let range = position_memo.range(&err.span());
    let message = err
        .text()
        .unwrap_or_else(|| err.header())
        .make_string(&theme);
    let named = err
        .named()
        .into_iter()
        .map(|(name, message)| format!("{name}: {}", message.make_string(&theme)));
    let related_information: Vec<_> = named
        .chain(err.help().map(|help| help.make_string(&theme)))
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
