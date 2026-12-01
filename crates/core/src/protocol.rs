//! Messages crossing the Rust ↔ TypeScript boundary.

use serde::{Deserialize, Serialize};
use tsify::Tsify;

use crate::model::{Rgb, Settings, TabId, TabInfo, WindowId, WorkspaceId};
use crate::persist::Persisted;
use crate::theme::ThemeColors;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct TabSnapshot {
    pub id: TabId,
    pub window_id: WindowId,
    #[serde(default)]
    pub workspace: Option<WorkspaceId>,
    pub pinned: bool,
    pub active: bool,
    pub hidden: bool,
    #[serde(default)]
    pub discarded: bool,
    #[serde(default)]
    pub audible: bool,
    pub last_accessed: f64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub fav_icon_url: Option<String>,
    #[serde(default)]
    pub opener_tab_id: Option<TabId>,
}

impl TabSnapshot {
    pub fn into_info(self) -> TabInfo {
        TabInfo {
            id: self.id,
            window_id: self.window_id,
            workspace: self.workspace,
            pinned: self.pinned,
            active: self.active,
            hidden: self.hidden,
            discarded: self.discarded,
            audible: self.audible,
            last_accessed: self.last_accessed,
            title: self.title,
            url: self.url,
            fav_icon_url: self.fav_icon_url,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct WindowSnapshot {
    pub id: WindowId,
    #[serde(default)]
    pub active_workspace: Option<WorkspaceId>,
    pub tabs: Vec<TabSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct Envelope {
    pub now_ms: f64,
    pub event: Event,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct ImportEntry {
    pub window_id: WindowId,
    pub id: WorkspaceId,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Event {
    Init {
        #[tsify(type = "unknown")]
        persisted: Option<serde_json::Value>, windows: Vec<WindowSnapshot>, fresh_id: WorkspaceId },
    TabCreated { tab: TabSnapshot },
    TabRemoved { tab_id: TabId, window_id: WindowId, window_closing: bool },
    TabActivated { tab_id: TabId, window_id: WindowId },
    TabUpdated {
        tab_id: TabId,
        #[serde(default)]
        pinned: Option<bool>,
        #[serde(default)]
        audible: Option<bool>,
        #[serde(default)]
        discarded: Option<bool>,
        #[serde(default)]
        hidden: Option<bool>,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        url: Option<String>,
        #[serde(default)]
        fav_icon_url: Option<String>,
    },
    TabAttached { tab_id: TabId, window_id: WindowId },
    WindowFocused { window_id: WindowId },
    WindowRemoved { window_id: WindowId },
    Tick,
    Action { action: UiAction },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum UiAction {
    Switch { window_id: WindowId, workspace_id: WorkspaceId },
    SwitchIndex { window_id: WindowId, index: usize },
    SwitchRelative { window_id: WindowId, delta: i32 },
    FocusTab { window_id: WindowId, tab_id: TabId },
    Create {
        window_id: WindowId,
        id: WorkspaceId,
        name: String,
        #[tsify(type = "string")]
        color: Rgb,
        icon: Option<String>,
    },
    Rename { id: WorkspaceId, name: String },
    Recolor {
        id: WorkspaceId,
        #[tsify(type = "string")]
        color: Rgb,
    },
    SetIcon { id: WorkspaceId, icon: Option<String> },
    Delete { id: WorkspaceId },
    Reorder { id: WorkspaceId, to_index: usize },
    MoveTab { tab_id: TabId, workspace_id: WorkspaceId },
    ImportWindows { target_window_id: WindowId, entries: Vec<ImportEntry> },
    SetSettings { settings: Settings },
    DismissOnboarding,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[allow(clippy::large_enum_variant)] // short-lived messages; boxing buys nothing
pub enum Command {
    SetWindowWorkspace { window_id: WindowId, workspace_id: WorkspaceId },
    ShowTabs { tab_ids: Vec<TabId> },
    ActivateTab { tab_id: TabId },
    CreateTab { window_id: WindowId },
    HideTabs { tab_ids: Vec<TabId> },
    CloseTabs { tab_ids: Vec<TabId> },
    DiscardTabs { tab_ids: Vec<TabId> },
    MoveTabsToWindow { tab_ids: Vec<TabId>, window_id: WindowId },
    SetTabWorkspace { tab_id: TabId, workspace_id: WorkspaceId },
    ApplyTheme { window_id: WindowId, colors: ThemeColors },
    ResetTheme { window_id: WindowId },
    SetActionIcon { window_id: WindowId, color: String, title: String },
    Persist { state: Persisted },
    BackupCorrupt {
        #[tsify(type = "unknown")]
        raw: serde_json::Value,
    },
    Render,
}
