//! `Message`, read through `Plain`

use diagnostic::Message;
use diagnostic::printer::{ErrorPrinter as _, Part, Plain};

#[test]
fn nil() {
    let m = Message::nil();
    assert!(m.is_nil());

    let m = m.append(Message::nil());
    assert!(m.is_nil());

    let m = m.append_if(false, || Message::text("test"));
    assert!(m.is_nil());

    let nil = Message::nil();
    let m = m.append_if(true, || nil);
    assert!(m.is_nil());

    let m = m.append_opt(None);
    assert!(m.is_nil());

    let m = Message::from(None);
    assert!(m.is_nil());
}

#[test]
fn basic() {
    let m = Message::text("Hello")
        .with_quoted("World")
        .with_line()
        .important()
        .with_text("Important Message")
        .normal()
        .with_text(" End.");

    let expected = "Hello\"World\"\nImportant Message End.";
    let result = Plain::default().message(&m, Part::Text);
    assert_eq!(result, expected);
}

#[test]
fn items_one_per_line_after_a_bullet() {
    let m = Message::items(["\"*)\"", "DIGIT"]);
    assert_eq!(
        Plain::default().message(&m, Part::Note),
        "- \"*)\"\n- DIGIT"
    );
}

#[test]
fn a_list_of_one_is_its_text_alone() {
    let m = Message::items(["\"*)\""]);
    assert_eq!(Plain::default().message(&m, Part::Note), "\"*)\"");
}

#[test]
fn nested_items_each_level_its_bullet_and_indent() {
    let d = Message::item("d");
    let c = Message::item("c").with_nested(d);
    let b = Message::item("b").with_nested(c);
    let m = Message::item("a").with_nested(b);
    assert_eq!(
        Plain::default().message(&m, Part::Note),
        "- a\n  * b\n    + c\n      - d"
    );
}

#[test]
fn intersperse() {
    let msgs = vec![
        Message::text("One"),
        Message::text("Two"),
        Message::text("Three"),
    ];
    let sep = Message::text(", ");
    let m = Message::intersperse(msgs, sep);

    let expected = "One, Two, Three";
    let result = Plain::default().message(&m, Part::Text);
    assert_eq!(result, expected);
}

#[test]
fn many_append() {
    let msg = Message::text("Start")
        .append(Message::text(" Middle").normal())
        .append(Message::text(" End").important());
    let expected = "Start Middle End";
    let result = Plain::default().message(&msg, Part::Text);
    assert_eq!(result, expected);
}

#[test]
fn append_opt_some_appended() {
    let m = Message::text("a").append_opt(Some(Message::text("b")));
    assert_eq!(Plain::default().message(&m, Part::Text), "ab");
}

#[test]
fn nested_without_an_item_after_the_text() {
    let m = Message::text("in:").with_nested(Message::item("a"));
    assert_eq!(Plain::default().message(&m, Part::Note), "in:\n- a");
}
