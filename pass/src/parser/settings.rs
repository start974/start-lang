//! Settings of a `Parser`.

use ir::location::SourceId;

/// settings of a `Parser`
#[derive(Debug, Default, Clone)]
pub struct Settings {
    /// source of the tokens, kept in the `pir::File`
    pub(super) source: SourceId,
    /// print the `pir`
    pub(super) debug: bool,
}

impl crate::Settings for Settings {
    type Builder = SettingsBuilder;
}

/// builds the `Settings`
#[derive(Debug, Default, Clone)]
pub struct SettingsBuilder {
    settings: Settings,
}

impl SettingsBuilder {
    /// source of the tokens, kept in the `pir::File`
    pub fn source(mut self, source: SourceId) -> Self {
        self.settings.source = source;
        self
    }

    /// print the `pir`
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
