//! Derives a full Firefox theme palette from a single workspace color.
//!
//! Every text color is pure white or pure black (whichever contrasts more), so
//! it meets WCAG AA (>= 4.58:1) against its background, whatever the input color.

use serde::{Deserialize, Serialize};
use tsify::Tsify;

use crate::model::Rgb;

const BLACK: Rgb = Rgb::new(0, 0, 0);
const WHITE: Rgb = Rgb::new(255, 255, 255);
const LIGHT_TEXT: Rgb = WHITE;
const DARK_TEXT: Rgb = BLACK;

/// Keys match `theme.colors` of the Firefox theme API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Tsify)]
pub struct ThemeColors {
    pub frame: String,
    pub frame_inactive: String,
    pub tab_background_text: String,
    pub tab_selected: String,
    pub tab_text: String,
    pub tab_line: String,
    pub toolbar: String,
    pub toolbar_text: String,
    pub toolbar_field: String,
    pub toolbar_field_text: String,
    pub toolbar_field_border: String,
    pub icons: String,
    pub sidebar: String,
    pub sidebar_text: String,
}

fn channel_to_linear(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG relative luminance.
pub fn luminance(c: Rgb) -> f64 {
    0.2126 * channel_to_linear(c.r) + 0.7152 * channel_to_linear(c.g) + 0.0722 * channel_to_linear(c.b)
}

/// WCAG contrast ratio, symmetric, in [1, 21].
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Linear interpolation in sRGB space: t = 0 → a, t = 1 → b.
fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let lerp = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    Rgb::new(lerp(a.r, b.r), lerp(a.g, b.g), lerp(a.b, b.b))
}

fn text_for(bg: Rgb) -> Rgb {
    if contrast(LIGHT_TEXT, bg) >= contrast(DARK_TEXT, bg) {
        LIGHT_TEXT
    } else {
        DARK_TEXT
    }
}

pub fn palette(c: Rgb) -> ThemeColors {
    let frame = mix(c, BLACK, 0.35);
    let frame_inactive = mix(c, BLACK, 0.45);
    let toolbar = mix(c, BLACK, 0.15);
    let field = mix(c, BLACK, 0.5);
    let toolbar_text = text_for(toolbar);
    ThemeColors {
        frame: frame.to_hex(),
        frame_inactive: frame_inactive.to_hex(),
        tab_background_text: text_for(frame).to_hex(),
        tab_selected: toolbar.to_hex(),
        tab_text: toolbar_text.to_hex(),
        tab_line: c.to_hex(),
        toolbar: toolbar.to_hex(),
        toolbar_text: toolbar_text.to_hex(),
        toolbar_field: field.to_hex(),
        toolbar_field_text: text_for(field).to_hex(),
        toolbar_field_border: mix(c, WHITE, 0.2).to_hex(),
        icons: toolbar_text.to_hex(),
        sidebar: toolbar.to_hex(),
        sidebar_text: toolbar_text.to_hex(),
    }
}
