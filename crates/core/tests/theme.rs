use workspaces_core::model::Rgb;
use workspaces_core::theme::{contrast, palette};

const BLACK: Rgb = Rgb::new(0, 0, 0);
const WHITE: Rgb = Rgb::new(255, 255, 255);

fn hex(s: &str) -> Rgb {
    Rgb::from_hex(s).unwrap()
}

#[test]
fn contrast_black_white_is_21() {
    assert!((contrast(BLACK, WHITE) - 21.0).abs() < 0.01);
    assert!((contrast(WHITE, BLACK) - 21.0).abs() < 0.01);
}

#[test]
fn text_contrast_aa_for_all_colors() {
    for r in (0..=255).step_by(51) {
        for g in (0..=255).step_by(51) {
            for b in (0..=255).step_by(51) {
                let p = palette(Rgb::new(r as u8, g as u8, b as u8));
                for (fg, bg) in [
                    (&p.tab_background_text, &p.frame),
                    (&p.toolbar_text, &p.toolbar),
                    (&p.tab_text, &p.tab_selected),
                    (&p.toolbar_field_text, &p.toolbar_field),
                    (&p.sidebar_text, &p.sidebar),
                ] {
                    assert!(contrast(hex(fg), hex(bg)) >= 4.5, "{fg} on {bg}");
                }
            }
        }
    }
}

#[test]
fn palette_is_deterministic_and_tinted() {
    let p = palette(hex("#5b8def"));
    assert_eq!(p, palette(hex("#5b8def")));
    assert_ne!(p.frame, p.toolbar);
    assert_eq!(p.tab_line, "#5b8def");
}

#[test]
fn palette_serializes_with_firefox_theme_keys() {
    let v = serde_json::to_value(palette(hex("#5b8def"))).unwrap();
    for key in ["frame", "tab_background_text", "toolbar_field_text", "sidebar_text", "icons"] {
        assert!(v.get(key).is_some(), "missing {key}");
    }
}
