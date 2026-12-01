use workspaces_core::model::{Rgb, Settings};

#[test]
fn rgb_hex_roundtrip() {
    assert_eq!(Rgb::from_hex("#7C5CFF"), Some(Rgb { r: 124, g: 92, b: 255 }));
    assert_eq!(Rgb { r: 124, g: 92, b: 255 }.to_hex(), "#7c5cff");
    assert_eq!(Rgb::from_hex("7c5cff"), None);
    assert_eq!(Rgb::from_hex("#zzzzzz"), None);
}

#[test]
fn rgb_serializes_as_hex_string() {
    assert_eq!(serde_json::to_string(&Rgb { r: 255, g: 0, b: 0 }).unwrap(), "\"#ff0000\"");
    let back: Rgb = serde_json::from_str("\"#00ff00\"").unwrap();
    assert_eq!(back, Rgb { r: 0, g: 255, b: 0 });
    assert!(serde_json::from_str::<Rgb>("\"green\"").is_err());
}

#[test]
fn settings_defaults() {
    let s = Settings::default();
    assert!(s.tint_enabled);
    assert_eq!(s.discard_after_minutes, 15);
}
