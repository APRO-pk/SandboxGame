//! Colour tokens shared by the 3D renderer, the glass HUD and pixel art.
//!
//! The source of truth is `assets/tokens/colors.json`. It is compiled into the
//! binary, parsed on first use, and checked by the tests below: every colour
//! parses, every ramp runs dark to light, and glass text stays readable over
//! both a white and a black scene with no blur (the glass HUD skill's rule).

use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SOURCE: &str = include_str!("../../../assets/tokens/colors.json");

/// An sRGB colour with 8 bits per channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Parse `#rrggbb`.
    pub fn parse(hex: &str) -> Result<Self, String> {
        let h = hex
            .strip_prefix('#')
            .ok_or_else(|| format!("{hex}: missing #"))?;
        if h.len() != 6 {
            return Err(format!("{hex}: expected #rrggbb"));
        }
        let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_err(|e| format!("{hex}: {e}"));
        Ok(Rgb {
            r: ch(0)?,
            g: ch(2)?,
            b: ch(4)?,
        })
    }

    /// WCAG 2 relative luminance, 0 for black to 1 for white.
    #[must_use]
    pub fn luminance(self) -> f64 {
        let lin = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// `self` drawn at `alpha` over `under`, blended in sRGB as CSS does.
    #[must_use]
    pub fn over(self, alpha: f64, under: Rgb) -> Rgb {
        let mix =
            |a: u8, b: u8| (alpha * f64::from(a) + (1.0 - alpha) * f64::from(b)).round() as u8;
        Rgb {
            r: mix(self.r, under.r),
            g: mix(self.g, under.g),
            b: mix(self.b, under.b),
        }
    }

    /// Linear-light RGB in 0..1, for the renderer.
    #[must_use]
    pub fn to_linear(self) -> [f32; 3] {
        let lin = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        [lin(self.r), lin(self.g), lin(self.b)]
    }
}

/// WCAG 2 contrast ratio between two colours, from 1 to 21.
#[must_use]
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (a.luminance(), b.luminance());
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// A translucent glass fill.
#[derive(Clone, Debug, Deserialize)]
pub struct Tint {
    pub color: String,
    pub alpha: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TextSet {
    pub primary: String,
    pub secondary: String,
    pub disabled: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Glass {
    pub panel: Tint,
    pub panel_solid: Tint,
    pub edge_highlight: Tint,
    pub focus_ring: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Text {
    pub on_panel: TextSet,
    pub on_panel_solid: TextSet,
}

/// The parsed token file.
#[derive(Clone, Debug, Deserialize)]
pub struct Tokens {
    pub version: u32,
    pub ramps: BTreeMap<String, Vec<String>>,
    pub glass: Glass,
    pub text: Text,
    pub accents: BTreeMap<String, String>,
    pub status: BTreeMap<String, String>,
    pub status_on_panel: BTreeMap<String, String>,
    pub status_on_panel_solid: BTreeMap<String, String>,
}

/// The tokens compiled into this build.
///
/// # Panics
/// Only if `colors.json` is malformed, which the tests in this crate prevent.
pub fn tokens() -> &'static Tokens {
    static TOKENS: OnceLock<Tokens> = OnceLock::new();
    TOKENS.get_or_init(|| serde_json::from_str(SOURCE).expect("assets/tokens/colors.json is valid"))
}

/// One material ramp as colours, dark to light.
#[must_use]
pub fn ramp(name: &str) -> Option<Vec<Rgb>> {
    tokens().ramps.get(name).map(|r| {
        r.iter()
            .map(|h| Rgb::parse(h).expect("valid ramp colour"))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 255,
    };
    const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };

    fn rgb(h: &str) -> Rgb {
        Rgb::parse(h).unwrap()
    }

    #[test]
    fn file_parses_and_every_colour_is_valid() {
        let t = tokens();
        assert_eq!(t.version, 1);
        for (name, r) in &t.ramps {
            assert_eq!(r.len(), 5, "ramp {name} needs five steps");
            for h in r {
                rgb(h);
            }
        }
        for h in t.accents.values().filter(|v| v.starts_with('#')) {
            rgb(h);
        }
        for set in [&t.status, &t.status_on_panel, &t.status_on_panel_solid] {
            for h in set.values().filter(|v| v.starts_with('#')) {
                rgb(h);
            }
        }
    }

    #[test]
    fn ramps_run_dark_to_light() {
        for name in tokens().ramps.keys() {
            let r = ramp(name).unwrap();
            for pair in r.windows(2) {
                assert!(
                    pair[0].luminance() < pair[1].luminance(),
                    "ramp {name} is not dark to light"
                );
            }
        }
    }

    /// Worst case over a white and a black scene, with no backdrop blur.
    fn worst_contrast(text: &str, tint: &Tint) -> f64 {
        let fg = rgb(text);
        let panel = rgb(&tint.color);
        [WHITE, BLACK]
            .into_iter()
            .map(|scene| contrast(fg, panel.over(tint.alpha, scene)))
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn glass_text_is_readable_over_any_scene() {
        let t = tokens();
        for (label, set, tint) in [
            ("panel", &t.text.on_panel, &t.glass.panel),
            ("panel_solid", &t.text.on_panel_solid, &t.glass.panel_solid),
        ] {
            let p = worst_contrast(&set.primary, tint);
            let s = worst_contrast(&set.secondary, tint);
            assert!(p >= 7.0, "{label} primary text contrast {p:.2} < 7");
            assert!(s >= 4.5, "{label} secondary text contrast {s:.2} < 4.5");
        }
    }

    /// Interface parts need 3:1 (WCAG 1.4.11) on their panel over any scene.
    fn worst_on(color: &str, tint: &Tint) -> f64 {
        let panel = rgb(&tint.color);
        [WHITE, BLACK]
            .into_iter()
            .map(|scene| contrast(rgb(color), panel.over(tint.alpha, scene)))
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn focus_ring_and_status_colours_show_on_their_panels() {
        let t = tokens();
        let ring = worst_on(&t.glass.focus_ring, &t.glass.panel);
        assert!(ring >= 3.0, "focus ring contrast {ring:.2} < 3");
        for (set, tint, label) in [
            (&t.status_on_panel, &t.glass.panel, "panel"),
            (
                &t.status_on_panel_solid,
                &t.glass.panel_solid,
                "panel_solid",
            ),
        ] {
            assert_eq!(set.len(), 3, "{label}: good, warning and critical");
            for (name, h) in set {
                let c = worst_on(h, tint);
                // Status colours are used for words, so they need text contrast.
                assert!(c >= 4.5, "status {name} on {label}: contrast {c:.2} < 4.5");
            }
        }
    }
}
