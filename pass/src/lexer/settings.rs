//! Settings of a `Lexer`.

/// settings of a `Lexer`
#[derive(Debug, Default, Clone, Copy)]
pub struct Settings {
    /// position of the first byte of the text in its source (REPL inputs
    /// follow each other in one source)
    pub(super) offset: usize,
    /// print the tokens
    pub(super) debug: bool,
}

impl crate::Settings for Settings {
    type Builder = SettingsBuilder;
}

/// builds the `Settings`
#[derive(Debug, Default, Clone, Copy)]
pub struct SettingsBuilder {
    settings: Settings,
}

impl SettingsBuilder {
    /// position of the first byte of the text in its source (REPL inputs
    /// follow each other in one source)
    pub fn offset(mut self, offset: usize) -> Self {
        self.settings.offset = offset;
        self
    }

    /// print the tokens
    pub fn debug(mut self, debug: bool) -> Self {
        self.settings.debug = debug;
        self
    }
}

impl crate::SettingsBuilder for SettingsBuilder {
    type Settings = Settings;

    fn build(self) -> Settings {
        self.settings
    }
}
