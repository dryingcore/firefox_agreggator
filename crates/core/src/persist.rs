//! Versioned persisted state (`storage.local["state"]`).

use serde::{Deserialize, Serialize};
use tsify::Tsify;

use crate::model::{Settings, Workspace};

pub const CURRENT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct Persisted {
    pub version: u32,
    pub workspaces: Vec<Workspace>,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub onboarding_done: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Loaded {
    Fresh,
    Ok(Persisted),
    Corrupt(serde_json::Value),
}

/// Never fails: unknown fields are ignored, and anything that cannot be
/// parsed is handed back as `Corrupt` so the caller can back it up.
pub fn load(raw: Option<serde_json::Value>) -> Loaded {
    match raw {
        None | Some(serde_json::Value::Null) => Loaded::Fresh,
        Some(v) => match serde_json::from_value::<Persisted>(v.clone()) {
            Ok(p) => Loaded::Ok(p),
            Err(_) => Loaded::Corrupt(v),
        },
    }
}
