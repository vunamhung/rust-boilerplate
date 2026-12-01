pub mod error;
pub mod models;
pub mod settings;

pub use error::CoreError;
pub use models::{NewNote, Note};
pub use settings::{AppConfig, ThemePreference, WindowGeometry};
