//! Settings of a `Typer`.

/// settings of a `Typer`
#[derive(Debug, Default, Clone, Copy)]
pub struct Settings {
    /// print the `tir`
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
    /// print the `tir`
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
