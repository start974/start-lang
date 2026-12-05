use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseEventKind};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use startlang::tui::app::{App, WHEEL};
use startlang::tui::editor::KEYS;
use startlang::tui::history::History;
use startlang::tui::output::NUMBERS;

fn app() -> App {
    App::new(History::default())
}

fn press(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    app.event(Event::Key(KeyEvent::new(code, modifiers)));
}

/// type `input` and run it
fn run(app: &mut App, input: &str) {
    app.event(Event::Paste(input.to_string()));
    press(app, KeyCode::Enter, KeyModifiers::NONE);
}

/// the screen of `app`, `width` × `height`, as lines of text
fn screen(app: &App, width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect()
}

/// the color of the left border of the sub-frame holding `text`
fn border_left_of(app: &App, text: &str, width: u16, height: u16) -> Option<Color> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    let lines = screen(app, width, height);
    let y = lines.iter().position(|line| line.contains(text))?;
    // the left border of the sub-frame: after the line numbers
    let x = 1 + NUMBERS as usize;
    assert_eq!(lines[y].chars().nth(x), Some('│'), "{lines:#?}");
    Some(terminal.backend().buffer()[(x as u16, y as u16)].fg)
}

#[test]
fn an_input_in_a_frame_with_its_name_and_line_numbers() {
    let mut app = app();
    run(&mut app, "def a := 3\n#eval a");
    let lines = screen(&app, 40, 16);
    assert!(lines[0].starts_with("┌ input_1 "), "{lines:#?}");
    assert!(lines[1].starts_with("│   1 │ def a := 3"), "{lines:#?}");
    // the summary of each command under it, in a green sub-frame
    assert!(lines[3].contains("│a : i32"), "{lines:#?}");
    assert!(lines[5].starts_with("│   2 │ #eval a"), "{lines:#?}");
    assert!(lines[7].contains("│3 : i32"), "{lines:#?}");
    assert_eq!(border_left_of(&app, "a : i32", 40, 16), Some(Color::Green));
}

#[test]
fn an_input_with_errors_and_its_report_in_a_red_frame() {
    let mut app = app();
    run(&mut app, "#eval b");
    let lines = screen(&app, 80, 30);
    assert!(lines[0].starts_with("┌ input_1 "), "{lines:#?}");
    assert!(lines[1].starts_with("│   1 │ #eval b"), "{lines:#?}");
    assert!(
        lines.iter().any(|line| line.contains("[RES-002] Error")),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|line| line.contains("input_1:1:7")),
        "{lines:#?}"
    );
    assert_eq!(
        border_left_of(&app, "[RES-002] Error", 80, 30),
        Some(Color::Red)
    );
}

#[test]
fn the_newest_outputs_at_the_bottom() {
    let mut app = app();
    for i in 0..10 {
        run(&mut app, &format!("#eval {i}"));
    }
    // 6 lines a frame: the last one shown, the first ones scrolled out
    let lines = screen(&app, 30, 12);
    assert!(
        lines.iter().any(|line| line.contains("input_10")),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|line| line.contains("9 : i32")),
        "{lines:#?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("input_1 ")),
        "{lines:#?}"
    );
    // the input area and the status line below
    assert!(lines[8].contains("input"), "{lines:#?}");
    assert!(lines[11].starts_with("Enter run"), "{lines:#?}");
}

#[test]
fn help_with_f1_or_alt_h() {
    for (code, modifiers) in [
        (KeyCode::F(1), KeyModifiers::NONE),
        (KeyCode::Char('h'), KeyModifiers::ALT),
    ] {
        let mut app = app();
        press(&mut app, code, modifiers);
        let lines = screen(&app, 80, 24);
        // the popup: its title and the keys
        assert!(
            lines.iter().any(|line| line.contains("┌ help ")),
            "{lines:#?}"
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains("Shift+Enter, Alt+Enter")),
            "{lines:#?}"
        );
        // the keys do not reach the input while the help is shown
        press(&mut app, KeyCode::Char('x'), KeyModifiers::NONE);
        assert_eq!(app.editor.input(), "");
        // the same key closes it
        press(&mut app, code, modifiers);
        assert!(!app.help);
    }
    // Esc closes it too
    let mut app = app();
    press(&mut app, KeyCode::F(1), KeyModifiers::NONE);
    press(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert!(!app.help);
}

#[test]
fn help_two_columns_sized_by_the_keys() {
    let mut app = app();
    press(&mut app, KeyCode::F(1), KeyModifiers::NONE);
    let lines = screen(&app, 100, 30);
    // the column (in characters) of `text` on the line of `key`
    let column = |key: &str, text: &str| {
        let line = lines
            .iter()
            .find(|line| line.contains(&format!("│{key} ")))
            .unwrap_or_else(|| panic!("{key}: {lines:#?}"));
        let byte = line.find(text).unwrap();
        line[..byte].chars().count()
    };
    // every action starts in the same column
    let actions: Vec<_> = KEYS
        .iter()
        .map(|(key, action)| column(key, action))
        .collect();
    assert!(actions.iter().all(|c| *c == actions[0]), "{lines:#?}");
    // two spaces after the longest key
    let keys = KEYS
        .iter()
        .map(|(key, _)| key.chars().count())
        .max()
        .unwrap();
    assert_eq!(actions[0] - column(KEYS[0].0, KEYS[0].0), keys + 2);
    // the frame as wide as the two columns and its borders
    let widest = KEYS
        .iter()
        .map(|(_, action)| action.chars().count())
        .max()
        .unwrap();
    let top = lines.iter().find(|line| line.contains("┌ help ")).unwrap();
    let frame = top.trim().chars().count();
    assert_eq!(frame, keys + 2 + widest + 2, "{lines:#?}");
}

#[test]
fn input_line_numbers_with_a_separator() {
    let mut app = app();
    app.event(Event::Paste("def a := 1\n#eval a".to_string()));
    let lines = screen(&app, 40, 12);
    assert!(lines[8].starts_with("│   1 │ def a := 1"), "{lines:#?}");
    assert!(lines[9].starts_with("│   2 │ #eval a"), "{lines:#?}");
}

#[test]
fn input_line_numbers_follow_its_scrolling() {
    let mut app = app();
    // 10 lines in an input area of 4 (half the screen, less its borders)
    let input: Vec<_> = (1..=10).map(|i| format!("#eval {i}.")).collect();
    app.event(Event::Paste(input.join("\n")));
    let lines = screen(&app, 40, 12);
    // the cursor on the last line: the last lines shown, numbered
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("│  10 │ #eval 10")),
        "{lines:#?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("│   1 │")),
        "{lines:#?}"
    );
}

#[test]
fn page_up_and_down_scroll_the_outputs() {
    let mut app = app();
    for i in 0..10 {
        run(&mut app, &format!("#eval {i}"));
    }
    let shows = |app: &App, text: &str| screen(app, 30, 12).iter().any(|line| line.contains(text));
    assert!(shows(&app, "input_10") && !shows(&app, "input_1 "));
    // up to the oldest, and no further
    for _ in 0..20 {
        press(&mut app, KeyCode::PageUp, KeyModifiers::NONE);
        screen(&app, 30, 12);
    }
    assert!(shows(&app, "input_1 ") && !shows(&app, "input_10"));
    // down to the newest, and no further
    for _ in 0..20 {
        press(&mut app, KeyCode::PageDown, KeyModifiers::NONE);
    }
    assert_eq!(app.scroll, 0);
    assert!(shows(&app, "input_10"));
    // a new input brings the view back to the newest
    press(&mut app, KeyCode::PageUp, KeyModifiers::NONE);
    assert!(app.scroll > 0);
    run(&mut app, "#eval 11");
    assert_eq!(app.scroll, 0);
}

#[test]
fn the_wheel_scrolls_the_outputs_not_the_history() {
    use crossterm::event::MouseEvent;
    let mut app = app();
    for i in 0..10 {
        run(&mut app, &format!("#eval {i}"));
    }
    screen(&app, 30, 12);
    let wheel = |kind| {
        Event::Mouse(MouseEvent {
            kind,
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        })
    };
    app.event(wheel(MouseEventKind::ScrollUp));
    assert_eq!(app.scroll, WHEEL);
    // the input is left as it is
    assert_eq!(app.editor.input(), "");
    app.event(wheel(MouseEventKind::ScrollDown));
    assert_eq!(app.scroll, 0);
}

#[test]
fn ctrl_l_clears_ctrl_d_quits() {
    let mut app = app();
    run(&mut app, "#eval 1");
    press(&mut app, KeyCode::Char('l'), KeyModifiers::CONTROL);
    assert!(app.outputs.is_empty());
    press(&mut app, KeyCode::Char('d'), KeyModifiers::CONTROL);
    assert!(app.quit());
    assert_eq!(app.history(), &History::from(vec!["#eval 1".to_string()]));
}
