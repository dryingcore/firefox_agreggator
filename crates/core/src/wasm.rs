//! JavaScript entry point. Values cross as plain JSON-compatible objects; the
//! TypeScript types are generated from the Rust ones by tsify.

use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::protocol::Envelope;
use crate::Engine;

#[wasm_bindgen(typescript_custom_section)]
const TS_ALIASES: &str = r#"
export type TabId = number;
export type WindowId = number;
"#;

fn to_js<T: Serialize>(v: &T) -> Result<JsValue, JsError> {
    v.serialize(&serde_wasm_bindgen::Serializer::json_compatible()).map_err(|e| JsError::new(&e.to_string()))
}

#[wasm_bindgen]
pub struct Core {
    engine: Engine,
}

#[wasm_bindgen]
impl Core {
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Core {
        Core { engine: Engine::new() }
    }

    /// Feeds one event; returns the commands to execute, in order.
    #[wasm_bindgen(unchecked_return_type = "Command[]")]
    pub fn handle(&mut self, #[wasm_bindgen(unchecked_param_type = "Envelope")] envelope: JsValue) -> Result<JsValue, JsError> {
        let env: Envelope = serde_wasm_bindgen::from_value(envelope).map_err(|e| JsError::new(&e.to_string()))?;
        to_js(&self.engine.handle(env))
    }

    #[wasm_bindgen(unchecked_return_type = "View")]
    pub fn view(&self, window_id: i32) -> Result<JsValue, JsError> {
        to_js(&self.engine.view(window_id))
    }
}
