//! The Orbitron typeface, embedded.
//!
//! All 4 OpenType variants ship as [`EmbeddedFont`] entries,
//! feature-gated per variant so a binary only carries the weights
//! it declares - plus `all` for the whole set [`ORBITRON`].
//! The font is OFL-licensed (`assets/FONT-LICENSE.txt`), upstream
//! at <https://github.com/theleagueof/orbitron>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `Orbitron-Black.otf` - black.
#[cfg(feature = "black")]
pub const ORBITRON_BLACK: EmbeddedFont = EmbeddedFont {
    name: "Orbitron-Black.otf",
    bytes: include_bytes!("../assets/Orbitron-Black.otf"),
};

/// `Orbitron-Bold.otf` - bold.
#[cfg(feature = "bold")]
pub const ORBITRON_BOLD: EmbeddedFont = EmbeddedFont {
    name: "Orbitron-Bold.otf",
    bytes: include_bytes!("../assets/Orbitron-Bold.otf"),
};

/// `Orbitron-Light.otf` - light.
#[cfg(feature = "light")]
pub const ORBITRON_LIGHT: EmbeddedFont = EmbeddedFont {
    name: "Orbitron-Light.otf",
    bytes: include_bytes!("../assets/Orbitron-Light.otf"),
};

/// `Orbitron-Medium.otf` - medium.
#[cfg(feature = "medium")]
pub const ORBITRON_MEDIUM: EmbeddedFont = EmbeddedFont {
    name: "Orbitron-Medium.otf",
    bytes: include_bytes!("../assets/Orbitron-Medium.otf"),
};

/// All bundled Orbitron variants.
#[cfg(feature = "all")]
pub const ORBITRON: EmbeddedFonts = EmbeddedFonts::new(&[ORBITRON_BLACK, ORBITRON_BOLD, ORBITRON_LIGHT, ORBITRON_MEDIUM]);
