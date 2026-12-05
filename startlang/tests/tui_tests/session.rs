use ir::location::SourceId;
use ratatui::text::Text;
use startlang::tui::output::Part;
use startlang::tui::session::*;

fn session() -> Session {
    Session::default()
}

/// a part as plain text: `Code` / `Summary` / `Error`, and its text
fn plain(part: &Part) -> (&'static str, String) {
    let text = |text: &Text| {
        text.lines
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    match part {
        Part::Code { text: code, .. } => ("Code", text(code)),
        Part::Summary(summary) => ("Summary", text(summary)),
        Part::Error(error) => ("Error", text(error)),
    }
}

/// the parts of `input`, run in `session`, as plain text
fn parts(session: &mut Session, input: &str) -> Vec<(&'static str, String)> {
    session.run(input).parts.iter().map(plain).collect()
}

fn part(kind: &'static str, text: &str) -> (&'static str, String) {
    (kind, text.to_string())
}

#[test]
fn each_command_formatted_with_its_summary() {
    let mut session = session();
    assert_eq!(
        parts(
            &mut session,
            "type   N:=u8\ndef a : N := 3\n#eval a #check a"
        ),
        [
            // a type definition has no summary
            part("Code", "type N := u8"),
            part("Code", "def a : N := 3"),
            // the type of `a` is the one `N` stands for
            part("Summary", "a : u8"),
            // each command, then its summary
            part("Code", "#eval a"),
            part("Summary", "3 : u8"),
            part("Code", "#check a"),
            part("Summary", "u8"),
        ]
    );
    assert_eq!(
        parts(&mut session, "(** the answer *)\ndef b := 42\n#help b"),
        [
            part("Code", "(** the answer *)\ndef b := 42"),
            part("Summary", "b : i32"),
            part("Code", "#help b"),
            part("Summary", "b : i32\n  the answer"),
        ]
    );
    // the type of a previous input, as written
    assert_eq!(
        parts(&mut session, "#help a"),
        [part("Code", "#help a"), part("Summary", "a : N")]
    );
}

#[test]
fn line_numbers_going_on() {
    let mut session = session();
    let output = session.run("def a := 1\n#eval a");
    let firsts: Vec<_> = output
        .parts
        .iter()
        .filter_map(|part| match part {
            Part::Code { first, .. } => Some(*first),
            Part::Summary(_) | Part::Error(_) => None,
        })
        .collect();
    assert_eq!(firsts, [0, 1]);
}

#[test]
fn each_input_its_own_source() {
    let mut session = session();
    assert_eq!(session.run("def a := 1").source, SourceId::Tui(1));
    // a definition of an input is used by the next ones
    let second = session.run("#eval a");
    assert_eq!(second.source, SourceId::Tui(2));
    assert!(matches!(second.parts.as_slice(), [_, Part::Summary(_)]));
}

#[test]
fn errors_with_their_place_in_the_input() {
    let mut session = session();
    session.run("#eval 1");
    let parts = parts(&mut session, "def a := 3   #eval not_exits");
    // the input as typed, then its errors
    assert_eq!(parts[0], part("Code", "def a := 3   #eval not_exits"));
    let (kind, report) = &parts[1];
    assert_eq!(*kind, "Error");
    assert!(
        report.contains("[RES-002] Error: Name not found."),
        "{report}"
    );
    // in the second input, its first line
    assert!(report.contains("input_2:1:20"), "{report}");
    assert_eq!(parts.len(), 2);
}

#[test]
fn input_with_an_error_is_forgotten() {
    let mut session = session();
    session.run("def a := 3 #eval not_exits");
    let parts = parts(&mut session, "#eval a");
    assert!(parts[1].1.contains("Variable a not found."), "{parts:?}");
}
