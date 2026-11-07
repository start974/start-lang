//! Diagnostics of a document: every pass on its text; errors become *error*
//! diagnostics, the outputs of `Eval`, `TypeOf` and `Help` *information*
//! diagnostics at their place.

use super::{backend::Backend, position_memo::PositionMemo};
use crate::compile::{Compiled, Output, evaluate, outputs};
use errors::{Error, Errors};
use ir::location::{SourceId, Span, Spanned};
use pass::codegen::{self, Codegen};
use pass::lexer::{self, Lexer};
use pass::lowering::{self, Lowerer};
use pass::parser::{self, Parser};
use pass::resolution::{self, Resolver};
use pass::typing::{self, Typer};
use pass::vm::Vm;
use pass::{Pass as _, Settings as _, SettingsBuilder as _};
use pp::{MessageTheme, Pretty, Theme};
use tower_lsp::lsp_types::{
    Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, Location, NumberOrString, Url,
};

/// diagnostics of the document `url` whose text is `content`
pub fn diagnostics(url: &Url, content: String) -> Vec<Diagnostic> {
    let mut position_memo = PositionMemo::new(content.clone());
    let source = SourceId::Url(url.to_string());
    match compile(source, &content) {
        Ok(compiled) => outputs(&compiled)
            .filter_map(|output| match output {
                Output::Defined => None,
                Output::Value(value, span) => Some(info(&mut position_memo, span, &value)),
                Output::Type(ty, span) => Some(info(&mut position_memo, span, ty)),
                Output::Help(help) => Some(info(&mut position_memo, help.span(), help)),
            })
            .collect(),
        Err(errs) => errs
            .into_iter()
            .map(|err| error(&mut position_memo, url, &err))
            .collect(),
    }
}

/// every pass on `text`; the next pass only runs if there is no error
fn compile(source: SourceId, text: &str) -> Result<Compiled, Errors> {
    let tokens = Lexer::new(lexer::Settings::builder().build()).run(text)?;
    let pir = Parser::new(parser::Settings::builder().source(source).build()).run(&tokens)?;
    let sir = Lowerer::new(lowering::Settings::builder().build()).run(&pir)?;
    let kir = Resolver::new(resolution::Settings::builder().build()).run(&sir)?;
    let tir = Typer::new(typing::Settings::builder().build()).run(&kir)?;
    let mut codegen = Codegen::new(codegen::Settings::builder().build());
    let lir = codegen.run(&tir)?;
    let mut vm = Vm::new();
    vm.run(&lir)?;
    let values = evaluate(&codegen, &vm, &tir)?;
    Ok(Compiled { pir, tir, values })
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
