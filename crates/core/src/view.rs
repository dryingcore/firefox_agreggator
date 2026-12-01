//! Read model sent to the sidebar.

use serde::{Deserialize, Serialize};
use tsify::Tsify;

use crate::model::{Settings, TabId, WindowId, WorkspaceId};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct TabView {
    pub id: TabId,
    pub title: String,
    pub url: String,
    pub fav_icon_url: Option<String>,
    pub active: bool,
    pub discarded: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceView {
    pub id: WorkspaceId,
    pub name: String,
    pub color: String,
    pub icon: Option<String>,
    pub tab_count: u32,
    pub is_active: bool,
    pub tabs: Vec<TabView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub window_id: WindowId,
    pub active_id: Option<WorkspaceId>,
    pub first_run: bool,
    pub other_window_count: u32,
    pub settings: Settings,
    pub workspaces: Vec<WorkspaceView>,
}
