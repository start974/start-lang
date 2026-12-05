//! The state of `startlang tui` and its drawing, without terminal: the
//! inputs run so far, the input being typed, the help.
//!
//! ```text
//! ┌ input_1 ─────────────────────────┐  ← an input: its name
//! │   1 │ def a := 3.                │  ← its code formatted, numbered
//! │       ┌────────────────────────┐ │
//! │       │a : i32                 │ │  ← the summary of the command (green)
//! │       └────────────────────────┘ │
//! │   2 │ Eval a.                    │
//! │       ┌────────────────────────┐ │
//! │       │3 : i32                 │ │
//! │       └────────────────────────┘ │
//! └──────────────────────────────────┘
//! ┌ input_2 ─────────────────────────┐
//! │   1 │ Eval   b.                  │  ← an input with errors: as typed
//! │       ┌────────────────────────┐ │
//! │       │[RES-002] Error: …          │ │  ← its errors (red)
//! │       └────────────────────────┘ │
//! └──────────────────────────────────┘
//! ┌ input ───────────────────────────┐
//! │ 1 def c := 'c'.                  │  ← the input area
//! └──────────────────────────────────┘
//!  Enter run · Shift+Enter / Alt+Enter new line · ↑ ↓ history · Alt+H help
//! ```

use super::editor::{Action, Editor, KEYS};
use super::history::History;
use super::output::{NUMBERS, Output};
use super::session::Session;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEventKind};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Widget};
use std::cell::Cell;

// ============================================================================
// App
// ============================================================================

/// lines scrolled by a notch of the mouse wheel
pub const WHEEL: u16 = 3;

/// the main keys, on the status line (all of them in the help)
const HINT: &str = "Enter run · Shift+Enter / Alt+Enter new line · ↑ ↓ history · \
                    PageUp / PageDown scroll · F1 / Alt+H help · Ctrl+D quit";

/// the TUI: a session, its outputs, the input area, the help
pub struct App {
    session: Session,
    pub editor: Editor,
    pub outputs: Vec<Output>,
    /// lines the outputs are scrolled up from the newest (0: at the bottom)
    pub scroll: u16,
    /// the height of the output area and how far it can scroll, as last
    /// drawn: the step and the limit of PageUp / PageDown
    view: Cell<(u16, u16)>,
    /// the help is shown over the rest
    pub help: bool,
    quit: bool,
}

impl App {
    pub fn new(history: History) -> Self {
        Self {
            session: Session::default(),
            editor: Editor::from(history),
            outputs: Vec::new(),
            scroll: 0,
            view: Cell::new((0, 0)),
            help: false,
            quit: false,
        }
    }

    /// the user asked to quit
    pub fn quit(&self) -> bool {
        self.quit
    }

    /// the inputs run, to save them
    pub fn history(&self) -> &History {
        self.editor.history()
    }

    /// handle an event of the terminal: a key, a paste
    pub fn event(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.key(key),
            Event::Paste(text) if !self.help => self.editor.paste(&text),
            // the wheel scrolls the outputs, wherever the mouse is
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::ScrollUp => self.scroll_up(WHEEL),
                MouseEventKind::ScrollDown => self.scroll_down(WHEEL),
                MouseEventKind::Down(_)
                | MouseEventKind::Up(_)
                | MouseEventKind::Drag(_)
                | MouseEventKind::Moved
                | MouseEventKind::ScrollLeft
                | MouseEventKind::ScrollRight => {}
            },
            Event::Paste(_) | Event::FocusGained | Event::FocusLost | Event::Resize(..) => {}
        }
    }

    fn key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            // F1 is kept by some terminals (GNOME Terminal): Alt+H too
            KeyCode::F(1) => self.help = !self.help,
            KeyCode::Char('h') if alt => self.help = !self.help,
            KeyCode::Esc if self.help => self.help = false,
            // the help is over the input: keys do not reach it
            _ if self.help => {}
            // half the output area at a time
            KeyCode::PageUp => self.scroll_up((self.view.get().0 / 2).max(1)),
            KeyCode::PageDown => self.scroll_down((self.view.get().0 / 2).max(1)),
            KeyCode::Backspace
            | KeyCode::Enter
            | KeyCode::Left
            | KeyCode::Right
            | KeyCode::Up
            | KeyCode::Down
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::Tab
            | KeyCode::BackTab
            | KeyCode::Delete
            | KeyCode::Insert
            | KeyCode::F(_)
            | KeyCode::Char(_)
            | KeyCode::Null
            | KeyCode::Esc
            | KeyCode::CapsLock
            | KeyCode::ScrollLock
            | KeyCode::NumLock
            | KeyCode::PrintScreen
            | KeyCode::Pause
            | KeyCode::Menu
            | KeyCode::KeypadBegin
            | KeyCode::Media(_)
            | KeyCode::Modifier(_) => match self.editor.key(key) {
                Action::None => {}
                Action::Run(input) => self.run(&input),
                Action::Quit => self.quit = true,
                Action::ClearOutputs => {
                    self.outputs.clear();
                    self.scroll = 0;
                }
            },
        }
    }

    /// scroll the outputs up by `lines`, up to the oldest
    fn scroll_up(&mut self, lines: u16) {
        self.scroll = (self.scroll + lines).min(self.view.get().1);
    }

    /// scroll the outputs down by `lines`, down to the newest
    fn scroll_down(&mut self, lines: u16) {
        self.scroll = self.scroll.saturating_sub(lines);
    }

    /// run `input`: its frame, with each command and its summary, or its
    /// errors
    fn run(&mut self, input: &str) {
        self.outputs.push(self.session.run(input));
        // back to the newest
        self.scroll = 0;
    }

    /// draw the whole TUI in `frame`
    pub fn draw(&self, frame: &mut Frame) {
        let input = self.editor.textarea().lines().len() as u16 + 2;
        let input = input.min(frame.area().height / 2);
        let [outputs, input, status] = Layout::vertical([
            Constraint::Min(1),
            Constraint::Length(input),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        self.draw_outputs(outputs, frame.buffer_mut());
        self.draw_input(input, frame);
        frame.render_widget(Line::from(HINT).dim(), status);
        if self.help {
            self.draw_help(frame);
        }
    }

    /// the input area: the text area, its line numbers with a separator
    /// (`   1 │ `) on the left, following its scrolling
    fn draw_input(&self, area: Rect, frame: &mut Frame) {
        let block = Block::bordered().title(" input ");
        let [numbers, text] = Layout::horizontal([Constraint::Length(NUMBERS), Constraint::Min(1)])
            .areas(block.inner(area));
        frame.render_widget(block, area);
        let textarea = self.editor.textarea();
        frame.render_widget(textarea, text);
        // the first line shown, known once the text area is drawn
        let (top, _) = textarea.scroll_offset();
        let count = textarea.lines().len();
        let lines: Vec<Line> = (usize::from(top)..count)
            .take(usize::from(numbers.height))
            .map(|row| Line::from(format!("{:>4} │ ", row + 1)).dim())
            .collect();
        frame.render_widget(Paragraph::new(lines), numbers);
    }

    /// the outputs, the newest at the bottom, scrolled up by `scroll`: drawn
    /// whole in a buffer of their height, then the lines shown copied (a
    /// block cut at the top is still drawn right)
    fn draw_outputs(&self, area: Rect, buf: &mut Buffer) {
        // shortcut: no wrapping of long lines; add a wrapped height if
        // outputs get long lines
        let height: u16 = self.outputs.iter().map(Output::height).sum();
        let all = Rect::new(0, 0, area.width, height);
        let mut drawn = Buffer::empty(all);
        let mut y = 0;
        for output in &self.outputs {
            let block = Rect::new(0, y, area.width, output.height());
            output.render(block, &mut drawn);
            y += output.height();
        }
        let shown = height.min(area.height);
        let max = height - shown;
        self.view.set((area.height, max));
        let first = max - self.scroll.min(max);
        for row in 0..shown {
            for col in 0..area.width {
                let cell = drawn[(col, first + row)].clone();
                buf[(area.x + col, area.y + row)] = cell;
            }
        }
    }

    /// the keys, over the rest: a column of keys, a column of actions, each
    /// as wide as its longest entry
    fn draw_help(&self, frame: &mut Frame) {
        let width = |text: &str| Span::raw(text).width();
        let keys = KEYS.iter().map(|(key, _)| width(key)).max().unwrap_or(0);
        let actions = KEYS
            .iter()
            .map(|(_, action)| width(action))
            .max()
            .unwrap_or(0);
        let lines: Vec<Line> = KEYS
            .iter()
            .map(|(key, action)| {
                let key = format!("{key}{}", " ".repeat(keys + 2 - width(key)));
                Line::from(vec![key.bold(), (*action).into()])
            })
            .collect();
        // the two columns, two spaces apart, and the borders
        let size = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        let area = frame.area().centered(
            Constraint::Length(size(keys + 2 + actions + 2)),
            Constraint::Length(size(KEYS.len() + 2)),
        );
        frame.render_widget(Clear, area);
        let block = Block::bordered()
            .title(" help ")
            .border_style(Style::new().fg(Color::Cyan));
        frame.render_widget(Paragraph::new(lines).block(block), area);
    }
}
