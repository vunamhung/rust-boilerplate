use app_core::ThemePreference;
use gpui::{App, Global, Hsla, WindowAppearance, rgb};

/// Semantic color palette for the pure-GPUI interface.
#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub background: Hsla,
    pub surface: Hsla,
    pub surface_hover: Hsla,
    pub border: Hsla,
    pub foreground: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub danger: Hsla,
}

impl ThemeColors {
    /// Default light color palette.
    #[must_use]
    pub fn light() -> Self {
        Self {
            background: rgb(0xFAFA_FA).into(),
            surface: rgb(0xFFFF_FF).into(),
            surface_hover: rgb(0xF4F4_F5).into(),
            border: rgb(0xE4E4_E7).into(),
            foreground: rgb(0x1818_1B).into(),
            muted_foreground: rgb(0x7171_7A).into(),
            accent: rgb(0x2563_EB).into(),
            accent_foreground: rgb(0xFFFF_FF).into(),
            danger: rgb(0xDC26_26).into(),
        }
    }

    /// Default dark color palette.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            background: rgb(0x0909_0B).into(),
            surface: rgb(0x1818_1B).into(),
            surface_hover: rgb(0x2727_2A).into(),
            border: rgb(0x2727_2A).into(),
            foreground: rgb(0xFAFA_FA).into(),
            muted_foreground: rgb(0xA1A1_AA).into(),
            accent: rgb(0x3B82_F6).into(),
            accent_foreground: rgb(0xFFFF_FF).into(),
            danger: rgb(0xEF44_44).into(),
        }
    }
}

/// Global GPUI theme state.
#[derive(Debug, Clone, Copy)]
pub struct AppTheme {
    pub colors: ThemeColors,
}

impl Global for AppTheme {}

/// Returns the active theme colors from GPUI global state.
#[must_use]
pub fn theme(cx: &App) -> ThemeColors {
    cx.try_global::<AppTheme>()
        .map_or_else(ThemeColors::dark, |t| t.colors)
}

/// Applies the user's [`ThemePreference`] to the global GPUI theme.
pub fn apply_theme(pref: ThemePreference, cx: &mut App) {
    let colors = match pref {
        ThemePreference::Light => ThemeColors::light(),
        ThemePreference::Dark => ThemeColors::dark(),
        ThemePreference::System => match cx.window_appearance() {
            WindowAppearance::Light | WindowAppearance::VibrantLight => ThemeColors::light(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeColors::dark(),
        },
    };
    cx.set_global(AppTheme { colors });
}

/// Cycles between Light and Dark theme preferences.
#[must_use]
pub fn next_theme_preference(current: ThemePreference) -> ThemePreference {
    match current {
        ThemePreference::Light => ThemePreference::Dark,
        ThemePreference::Dark | ThemePreference::System => ThemePreference::Light,
    }
}
