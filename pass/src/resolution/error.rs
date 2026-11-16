//! Diagnostics of the resolution errors: names that resolve to no definition,
//! or to a definition of the other kind (types and expressions share one
//! namespace).

use errors::{Error, Message};
use ir::location::Span;
use ir::sir;

// what is done with an error (`recovered`)
/// a name that resolves to nothing
pub(super) const REPLACED: &str = "the name is replaced by an error, not checked further";
/// a definition whose name is already defined (`Code`)
pub(super) const LEFT_OUT_DEF: &str = "the definition is left out, its uses are not checked";
/// a `help` of no definition
pub(super) const LEFT_OUT_COMMAND: &str = "the command is left out";

/// what a name is expected to be, where it is used
#[derive(Debug, Clone, Copy)]
pub enum Expected {
    Any,
    Expression,
    Type,
}

/// no definition named `name` is visible
pub fn variable_not_found(name: &str, expected: Expected, span: Span) -> Error {
    Error::new(301, Message::text("Name not found."))
        .with_span(span)
        .with_text(
            Message::text(match expected {
                // `help` takes both kinds
                Expected::Any => "Name ",
                Expected::Expression => "Variable ",
                Expected::Type => "Type ",
            })
            .append(Message::text(name).important())
            .with_text(" not found."),
        )
        .with_help(
            Message::text("define ")
                .append(Message::text(name).important())
                .with_text(" before this use, or check its spelling"),
        )
}

/// `name` is a type, where an expression is expected
pub fn type_used_as_expression(name: &str, span: Span) -> Error {
    wrong_kind(name, "a type", "an expression", span)
}

/// `name` is an expression, where a type is expected
pub fn expression_used_as_type(name: &str, span: Span) -> Error {
    wrong_kind(name, "an expression", "a type", span)
}

/// `name` is `found`, used as `expected`
fn wrong_kind(name: &str, found: &str, expected: &str, span: Span) -> Error {
    Error::new(303, Message::text("Wrong kind of name."))
        .with_span(span)
        .with_text(
            Message::text(name)
                .important()
                .with_text(format!(" is {found}, used as {expected}.")),
        )
        .with_help(
            Message::text("write ")
                .append(Message::text(expected))
                .with_text(" here"),
        )
}

/// `name`, at `span`, is defined a second time in a file where a name is
/// defined once (`Code`)
pub fn defined_twice(name: &str, span: Span) -> Error {
    Error::new(304, Message::text("Name defined twice."))
        .with_span(span)
        .with_text(
            Message::text(name)
                .important()
                .with_text(" is already defined in this file."),
        )
        .with_help(Message::text("rename one of the two definitions"))
}

/// the definitions named `names` use each other, each one the next, the
/// last one the first: reported on the first name
pub fn cycle(names: Vec<&sir::Node<String>>) -> Error {
    // `a → b → a`
    let shown =
        (names.iter().chain(&names[..1])).map(|name| Message::text(&name.value).important());
    Error::new(305, Message::text("Cycle of definitions."))
        .with_span(names[0].span)
        .with_text(
            Message::intersperse(shown, Message::text(" → "))
                .with_text(": each one uses the next."),
        )
        .with_help(Message::text(
            "a definition cannot use itself, even through others",
        ))
}

/// a command (`eval`, `typeof`, `help`), at `span`, in a file of code
pub fn command_outside_a_sandbox(span: Span) -> Error {
    Error::new(306, Message::text("Command outside a sandbox."))
        .with_span(span)
        .with_text(Message::text("A file of code (`.scod`) has no command."))
        .with_help(Message::text(
            "write the commands (`eval`, `typeof`, `help`) in a `.snbx`, or in the TUI",
        ))
}
