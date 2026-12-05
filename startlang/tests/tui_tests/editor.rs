use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use startlang::tui::editor::{Action, Editor};
use startlang::tui::history::{History, decode, encode};

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

fn plain(code: KeyCode) -> KeyEvent {
    key(code, KeyModifiers::NONE)
}

/// type `text`, a key per character
fn type_text(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        assert_eq!(editor.key(plain(KeyCode::Char(c))), Action::None);
    }
}

fn editor() -> Editor {
    Editor::from(History::default())
}

#[test]
fn enter_runs_the_whole_input() {
    let mut editor = editor();
    type_text(&mut editor, "def a := 1");
    editor.key(key(KeyCode::Enter, KeyModifiers::SHIFT));
    type_text(&mut editor, "#eval a");
    assert_eq!(
        editor.key(plain(KeyCode::Enter)),
        Action::Run("def a := 1\n#eval a".to_string())
    );
    assert_eq!(editor.input(), "");
    // a blank input does not run
    type_text(&mut editor, "  ");
    assert_eq!(editor.key(plain(KeyCode::Enter)), Action::None);
}

#[test]
fn alt_enter_is_a_new_line_too() {
    let mut editor = editor();
    type_text(&mut editor, "def a := 1");
    editor.key(key(KeyCode::Enter, KeyModifiers::ALT));
    type_text(&mut editor, "#eval a");
    assert_eq!(editor.input(), "def a := 1\n#eval a");
}

#[test]
fn keys_of_a_shell() {
    let mut editor = Editor::from(History::from(vec!["#eval 1".to_string()]));
    let ctrl = |c| key(KeyCode::Char(c), KeyModifiers::CONTROL);
    type_text(&mut editor, "def a := 2");
    // Ctrl+U deletes to the start of the line, Ctrl+Y pastes it back
    editor.key(ctrl('u'));
    assert_eq!(editor.input(), "");
    editor.key(ctrl('y'));
    assert_eq!(editor.input(), "def a := 2");
    // Ctrl+A / Ctrl+E: start / end of the line
    editor.key(ctrl('a'));
    assert_eq!(editor.textarea().cursor().1, 0);
    editor.key(ctrl('e'));
    assert_eq!(editor.textarea().cursor().1, 10);
    // Alt+← / Alt+→: a word back / forward
    editor.key(key(KeyCode::Left, KeyModifiers::ALT));
    assert_eq!(editor.textarea().cursor().1, 9);
    editor.key(key(KeyCode::Right, KeyModifiers::ALT));
    assert_eq!(editor.textarea().cursor().1, 10);
    // Ctrl+W deletes the word before
    editor.key(ctrl('w'));
    assert_eq!(editor.input(), "def a := ");
    // Ctrl+P / Ctrl+N: the history
    editor.key(ctrl('p'));
    assert_eq!(editor.input(), "#eval 1");
    editor.key(ctrl('n'));
    assert_eq!(editor.input(), "def a := ");
}

#[test]
fn released_keys_ignored() {
    let mut editor = editor();
    let mut release = plain(KeyCode::Char('x'));
    release.kind = KeyEventKind::Release;
    assert_eq!(editor.key(release), Action::None);
    assert_eq!(editor.input(), "");
}

#[test]
fn up_and_down_through_the_history() {
    let mut editor = Editor::from(History::from(vec![
        "#eval 1".to_string(),
        "def a := 2\n#eval a".to_string(),
    ]));
    type_text(&mut editor, "#eval 3");
    // the newest input, whole, the cursor on its first line
    editor.key(plain(KeyCode::Up));
    assert_eq!(editor.input(), "def a := 2\n#eval a");
    assert_eq!(editor.textarea().cursor().0, 0);
    editor.key(plain(KeyCode::Up));
    assert_eq!(editor.input(), "#eval 1");
    // the oldest: ↑ does nothing more
    editor.key(plain(KeyCode::Up));
    assert_eq!(editor.input(), "#eval 1");
    // ↓: back to the newest, the cursor on its last line, then the draft
    editor.key(plain(KeyCode::Down));
    assert_eq!(editor.input(), "def a := 2\n#eval a");
    assert_eq!(editor.textarea().cursor().0, 1);
    editor.key(plain(KeyCode::Down));
    assert_eq!(editor.input(), "#eval 3");
}

#[test]
fn arrows_move_the_cursor_inside_an_input() {
    let mut editor = editor();
    type_text(&mut editor, "def a := 1");
    editor.key(key(KeyCode::Enter, KeyModifiers::SHIFT));
    type_text(&mut editor, "#eval a");
    editor.key(plain(KeyCode::Enter));
    type_text(&mut editor, "x");
    editor.key(key(KeyCode::Enter, KeyModifiers::SHIFT));
    type_text(&mut editor, "y");
    // on the second line: ↑ moves to the first one
    editor.key(plain(KeyCode::Up));
    assert_eq!(editor.input(), "x\ny");
    assert_eq!(editor.textarea().cursor().0, 0);
    // Ctrl+↑ recalls from anywhere
    editor.key(plain(KeyCode::Down));
    editor.key(key(KeyCode::Up, KeyModifiers::CONTROL));
    assert_eq!(editor.input(), "def a := 1\n#eval a");
}

#[test]
fn a_recalled_input_is_a_copy() {
    let mut editor = Editor::from(History::from(vec!["#eval 1".to_string()]));
    editor.key(plain(KeyCode::Up));
    editor.key(plain(KeyCode::Backspace));
    type_text(&mut editor, "2");
    assert_eq!(
        editor.key(plain(KeyCode::Enter)),
        Action::Run("#eval 2".to_string())
    );
    // the old input is still there, the new one after it
    assert_eq!(
        editor.history(),
        &History::from(vec!["#eval 1".to_string(), "#eval 2".to_string()])
    );
    editor.key(plain(KeyCode::Up));
    assert_eq!(editor.input(), "#eval 2");
    editor.key(plain(KeyCode::Up));
    assert_eq!(editor.input(), "#eval 1");
}

#[test]
fn ctrl_c_ctrl_d_ctrl_l() {
    let mut editor = editor();
    type_text(&mut editor, "#eval 1");
    let ctrl = |c| key(KeyCode::Char(c), KeyModifiers::CONTROL);
    // Ctrl+D edits a non-empty input
    assert_eq!(editor.key(ctrl('d')), Action::None);
    assert_eq!(editor.key(ctrl('l')), Action::ClearOutputs);
    assert_eq!(editor.key(ctrl('c')), Action::None);
    assert_eq!(editor.input(), "");
    assert_eq!(editor.key(ctrl('c')), Action::Quit);
    assert_eq!(editor.key(ctrl('d')), Action::Quit);
}

#[test]
fn paste_keeps_the_line_breaks() {
    let mut editor = editor();
    editor.paste("def a := 1\r\n#eval a");
    assert_eq!(editor.input(), "def a := 1\n#eval a");
    assert_eq!(editor.textarea().lines().len(), 2);
}

#[test]
fn same_input_twice_kept_once() {
    let mut history = History::default();
    history.push("#eval 1".to_string());
    history.push("#eval 1".to_string());
    assert_eq!(history.previous(""), Some("#eval 1"));
    assert_eq!(history.previous(""), None);
}

#[test]
fn history_file_one_input_per_line() {
    for input in ["#eval 1", "def a := 1\n#eval a", "def c := '\\\\'", "a\\nb"] {
        assert_eq!(decode(&encode(input)), input);
        assert!(!encode(input).contains('\n'));
    }
    let dir = std::env::temp_dir().join("startlang_history_test");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("history.txt");
    let history = History::from(vec![
        "#eval 1".to_string(),
        "def a := 1\n#eval a".to_string(),
    ]);
    history.save(&path).unwrap();
    assert_eq!(History::load(&path), history);
    // no file: an empty history
    assert_eq!(History::load(&dir.join("none.txt")), History::default());
}
