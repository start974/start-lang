//! Settings of a `Resolver`.

/// settings of a `Resolver`
#[derive(Debug, Default, Clone, Copy)]
pub struct Settings {
    /// print the `kir`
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
    /// print the `kir`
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
