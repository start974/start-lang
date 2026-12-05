//! The terminal of `startlang tui`: alternate screen, raw mode, bracketed
//! paste, mouse capture and keyboard enhancement while the TUI runs; the terminal is
//! restored when it stops, and on panic.

use crossterm::event::{
    DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::supports_keyboard_enhancement;
use ratatui::DefaultTerminal;
use std::io::{self, stdout};

// ============================================================================
// Terminal
// ============================================================================

/// the terminal in the mode of the TUI; restored when dropped
pub struct Terminal {
    pub inner: DefaultTerminal,
}

impl Terminal {
    /// put the terminal in the mode of the TUI
    pub fn init() -> io::Result<Self> {
        // raw mode, alternate screen, and a panic hook that leaves them
        let inner = ratatui::try_init()?;
        set_panic_hook();
        // the mouse wheel as mouse events, to scroll the outputs: without it,
        // the terminal sends it as ↑ / ↓, which go through the history
        execute!(stdout(), EnableBracketedPaste, EnableMouseCapture)?;
        // Shift+Enter is only reported with the keyboard enhancement (kitty
        // protocol); without it, Alt+Enter inserts a new line
        if supports_keyboard_enhancement().unwrap_or(false) {
            execute!(
                stdout(),
                PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
            )?;
        }
        Ok(Self { inner })
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        leave_modes();
        ratatui::restore();
    }
}

// ============================================================================
// Leaving
// ============================================================================

/// leave what `ratatui::restore` does not: bracketed paste, mouse capture
/// and keyboard enhancement (popping flags never pushed is ignored by the
/// terminal)
fn leave_modes() {
    // nothing more to do if the terminal does not answer
    let _ = execute!(
        stdout(),
        PopKeyboardEnhancementFlags,
        DisableMouseCapture,
        DisableBracketedPaste
    );
}

/// on panic, leave the modes, then the hook of `ratatui` restores the rest
fn set_panic_hook() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        leave_modes();
        hook(info);
    }));
}
