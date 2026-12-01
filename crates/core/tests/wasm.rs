#![cfg(target_arch = "wasm32")]

use js_sys::{Array, Reflect};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;
use workspaces_core::wasm::Core;

fn get(v: &JsValue, key: &str) -> JsValue {
    Reflect::get(v, &JsValue::from_str(key)).unwrap()
}

#[wasm_bindgen_test]
fn wasm_handle_roundtrip() {
    let envelope = js_sys::JSON::parse(
        r#"{"nowMs": 1000, "event": {"type": "init", "persisted": null, "freshId": "p",
            "windows": [{"id": 1, "activeWorkspace": null, "tabs": [
              {"id": 10, "windowId": 1, "pinned": false, "active": true, "hidden": false, "lastAccessed": 5}
            ]}]}}"#,
    )
    .unwrap();
    let mut core = Core::new();
    let cmds: Array = core.handle(envelope).unwrap().into();
    let types: Vec<String> = cmds.iter().map(|c| get(&c, "type").as_string().unwrap()).collect();
    assert!(types.contains(&"persist".to_string()), "{types:?}");
    assert!(types.contains(&"applyTheme".to_string()), "{types:?}");
    // Theme colors must cross as a plain object with Firefox keys.
    let theme = cmds.iter().find(|c| get(c, "type").as_string().as_deref() == Some("applyTheme")).unwrap();
    assert!(get(&get(&theme, "colors"), "tab_background_text").is_string());

    let view = core.view(1).unwrap();
    let ws = Array::from(&get(&view, "workspaces"));
    assert_eq!(get(&ws.get(0), "name").as_string().as_deref(), Some("Pessoal"));
    assert_eq!(get(&view, "firstRun").as_bool(), Some(true));
}

#[wasm_bindgen_test]
fn wasm_rejects_malformed_envelope() {
    let mut core = Core::new();
    assert!(core.handle(JsValue::from_str("nope")).is_err());
}
