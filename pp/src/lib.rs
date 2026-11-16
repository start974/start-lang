//! Deprecated: the IRs are printed by the printer of `ir` (`Pretty`,
//! `Printer`, `Theme`), with the themes of `startlang/src/theme`; removed
//! once nothing uses it.

pub mod color_info;
mod doc;
pub mod error_theme;
pub mod message_theme;
pub mod pretty;
pub mod stream_colored;
pub mod theme;

pub use color_info::ColorInfo;
pub use doc::Doc;
pub use error_theme::ErrorTheme;
pub use message_theme::MessageTheme;
pub use pretty::Pretty;
pub use pretty::PrettyPrecedence;
pub use stream_colored::StreamColored;
pub use theme::Theme;
