//! The riku design tokens: colors, sizes and fonts. Corners are square
//! everywhere, so there is no radius token. Colors come in a dark and a
//! light palette; the window follows the macOS appearance.

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, Hsla, Pixels, WindowAppearance, px, rgb};

/// A color role; its value depends on the active palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token(usize);

pub const CANVAS: Token = Token(0);
pub const INSET: Token = Token(1);
pub const SURFACE: Token = Token(2);
pub const RAISED: Token = Token(3);
pub const LINE: Token = Token(4);
pub const LINE_STRONG: Token = Token(5);
pub const DIVIDER: Token = Token(6);
pub const TEXT: Token = Token(7);
pub const TEXT_2: Token = Token(8);
pub const TEXT_3: Token = Token(9);
pub const ALIVE: Token = Token(10);
pub const WARN: Token = Token(11);
pub const DANGER: Token = Token(12);
pub const DANGER_TEXT: Token = Token(13);
pub const INFO: Token = Token(14);
pub const TRACK: Token = Token(15);
pub const HOVER_SECONDARY: Token = Token(16);
pub const HOVER_SECONDARY_LINE: Token = Token(17);
pub const HOVER_GHOST: Token = Token(18);
pub const HOVER_PRIMARY: Token = Token(19);
pub const DISABLED: Token = Token(20);

const TOKENS: usize = 21;

/// The riku dashboard palette, in token order.
const DARK: [u32; TOKENS] = [
    0x0A0C0F, 0x0E1115, 0x111419, 0x161A20, 0x222832, 0x2F3642, 0x1B2028, 0xE8EBF0, 0xA6AEBB,
    0x808998, 0x45D483, 0xF2B84B, 0xFF6F69, 0xFF8A85, 0x72B4F6, 0x1E232B, 0x1D222A, 0x3A4250,
    0x1A1E25, 0xFFFFFF, 0x13161B,
];

/// The same roles for a light window: accents darkened to keep contrast
/// on white, surfaces stepping down from white instead of up from black.
const LIGHT: [u32; TOKENS] = [
    0xF5F6F8, 0xEEF0F3, 0xFFFFFF, 0xF1F3F6, 0xDDE1E7, 0xC5CBD4, 0xE8EBEF, 0x14171C, 0x4B5361,
    0x687080, 0x1A8F50, 0x9A6200, 0xD93B35, 0xC2322C, 0x2B78CC, 0xE4E7EC, 0xE9ECF0, 0xB5BCC7,
    0xECEEF2, 0x000000, 0xF0F2F5,
];

pub const SANS: &str = "Geist";
pub const MONO: &str = "Geist Mono";

pub const WINDOW_W: f32 = 1040.;
pub const WINDOW_H: f32 = 760.;
pub const TITLE_H: f32 = 44.;
pub const FOOT_H: f32 = 72.;
pub const GUTTER: f32 = 28.;
pub const BUTTON_H: f32 = 36.;

const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    include_bytes!("../assets/fonts/GeistMono-SemiBold.ttf"),
];

static LIGHT_ON: AtomicBool = AtomicBool::new(false);

/// The palette the user picked in Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Follows the macOS appearance.
    #[default]
    System,
    Light,
    Dark,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::System, Mode::Light, Mode::Dark];

    pub fn name(self) -> &'static str {
        match self {
            Mode::System => "system",
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }

    /// Reads a saved name; anything else means System.
    pub fn parse(text: &str) -> Mode {
        Mode::ALL
            .into_iter()
            .find(|m| m.name() == text.trim())
            .unwrap_or_default()
    }
}

/// Whether `mode` draws light under the window's `appearance`.
fn is_light(mode: Mode, appearance: WindowAppearance) -> bool {
    match mode {
        Mode::Light => true,
        Mode::Dark => false,
        Mode::System => matches!(
            appearance,
            WindowAppearance::Light | WindowAppearance::VibrantLight
        ),
    }
}

/// Picks the palette for this frame.
pub fn apply(mode: Mode, appearance: WindowAppearance) {
    LIGHT_ON.store(is_light(mode, appearance), Ordering::Relaxed);
}

fn hex(t: Token) -> u32 {
    if LIGHT_ON.load(Ordering::Relaxed) {
        LIGHT[t.0]
    } else {
        DARK[t.0]
    }
}

pub fn c(t: Token) -> Hsla {
    rgb(hex(t)).into()
}

/// A token with an alpha, for tinted badge fills and halos.
pub fn ca(t: Token, alpha: f32) -> Hsla {
    let mut color = c(t);
    color.a = alpha;
    color
}

pub fn gutter() -> Pixels {
    px(GUTTER)
}

/// Registers the bundled fonts; call before any window opens.
pub fn load_fonts(cx: &App) {
    let fonts = FONTS.iter().map(|f| Cow::Borrowed(*f)).collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("[-] fonts: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palettes_differ_for_every_role() {
        for i in 0..TOKENS {
            if DARK[i] == LIGHT[i] {
                panic!("token {i} has the same color in both palettes");
            }
        }
    }

    #[test]
    fn system_follows_the_window_and_a_pick_overrides_it() {
        assert!(is_light(Mode::System, WindowAppearance::Light));
        assert!(!is_light(Mode::System, WindowAppearance::Dark));
        assert!(is_light(Mode::Light, WindowAppearance::Dark));
        assert!(!is_light(Mode::Dark, WindowAppearance::VibrantLight));
    }

    #[test]
    fn modes_round_trip_through_their_names() {
        for m in Mode::ALL {
            assert_eq!(Mode::parse(m.name()), m);
        }
        assert_eq!(Mode::parse("light\n"), Mode::Light);
        assert_eq!(Mode::parse("sepia"), Mode::System);
    }
}
