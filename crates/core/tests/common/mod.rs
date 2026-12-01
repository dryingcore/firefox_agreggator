#![allow(dead_code)]

use std::collections::BTreeSet;

use serde_json::{json, Value};
use workspaces_core::model::{TabId, WindowId, WorkspaceId};
use workspaces_core::protocol::{Command, Envelope, Event, TabSnapshot, UiAction, WindowSnapshot};
use workspaces_core::Engine;

pub fn tab(id: TabId, win: WindowId, ws: Option<&str>) -> TabSnapshot {
    TabSnapshot {
        id,
        window_id: win,
        workspace: ws.map(WorkspaceId::from),
        pinned: false,
        active: false,
        hidden: false,
        discarded: false,
        audible: false,
        last_accessed: id as f64,
        title: format!("Tab {id}"),
        url: format!("https://example.com/{id}"),
        fav_icon_url: None,
        opener_tab_id: None,
    }
}
pub fn with_active(mut t: TabSnapshot) -> TabSnapshot {
    t.active = true;
    t
}
pub fn hidden(mut t: TabSnapshot) -> TabSnapshot {
    t.hidden = true;
    t
}
pub fn pinned(mut t: TabSnapshot) -> TabSnapshot {
    t.pinned = true;
    t
}
pub fn accessed(mut t: TabSnapshot, at: f64) -> TabSnapshot {
    t.last_accessed = at;
    t
}

pub fn window(id: WindowId, active: Option<&str>, tabs: Vec<TabSnapshot>) -> WindowSnapshot {
    WindowSnapshot { id, active_workspace: active.map(WorkspaceId::from), tabs }
}

/// Workspaces given as (id, color); the name equals the id.
pub fn persisted(ws: &[(&str, &str)]) -> Value {
    persisted_with(ws, json!({"tintEnabled": true, "discardAfterMinutes": 15}))
}
pub fn persisted_with(ws: &[(&str, &str)], settings: Value) -> Value {
    let list: Vec<Value> = ws.iter().map(|(id, c)| json!({"id": id, "name": id, "color": c})).collect();
    json!({"version": 1, "workspaces": list, "settings": settings, "onboardingDone": true})
}

pub const T0: f64 = 1_000_000.0;

pub fn init(e: &mut Engine, persisted: Option<Value>, windows: Vec<WindowSnapshot>) -> Vec<Command> {
    e.handle(Envelope { now_ms: T0, event: Event::Init { persisted, windows, fresh_id: "fresh".into() } })
}
pub fn init_fresh(e: &mut Engine, fresh_id: &str, windows: Vec<WindowSnapshot>) -> Vec<Command> {
    e.handle(Envelope { now_ms: T0, event: Event::Init { persisted: None, windows, fresh_id: fresh_id.into() } })
}

/// Sends an event at `at`.
pub fn ev_at(e: &mut Engine, at: f64, event: Event) -> Vec<Command> {
    e.handle(Envelope { now_ms: at, event })
}
pub fn ev(e: &mut Engine, event: Event) -> Vec<Command> {
    ev_at(e, T0 + 10_000.0, event)
}
pub fn act(e: &mut Engine, action: UiAction) -> Vec<Command> {
    ev(e, Event::Action { action })
}

pub fn set(ids: impl IntoIterator<Item = TabId>) -> BTreeSet<TabId> {
    ids.into_iter().collect()
}
pub fn shown(cmds: &[Command]) -> BTreeSet<TabId> {
    cmds.iter()
        .flat_map(|c| match c {
            Command::ShowTabs { tab_ids } => tab_ids.clone(),
            _ => vec![],
        })
        .collect()
}
pub fn hidden_ids(cmds: &[Command]) -> BTreeSet<TabId> {
    cmds.iter()
        .flat_map(|c| match c {
            Command::HideTabs { tab_ids } => tab_ids.clone(),
            _ => vec![],
        })
        .collect()
}
pub fn has(cmds: &[Command], f: impl Fn(&Command) -> bool) -> bool {
    cmds.iter().any(f)
}
pub fn pos(cmds: &[Command], f: impl Fn(&Command) -> bool) -> usize {
    cmds.iter().position(f).unwrap_or_else(|| panic!("command not found in {cmds:#?}"))
}
pub fn ws_of(e: &Engine, tab: TabId) -> Option<String> {
    e.state().tabs.get(&tab).and_then(|t| t.workspace.as_ref().map(|w| w.0.clone()))
}
pub fn active_of(e: &Engine, win: WindowId) -> Option<String> {
    e.state().active_by_window.get(&win).map(|w| w.0.clone())
}

/// Applies the browser-visible effect of commands to a snapshot, the way the
/// shell would, so a second Init can check idempotence.
pub fn apply(windows: &mut [WindowSnapshot], cmds: &[Command]) {
    for c in cmds {
        for w in windows.iter_mut() {
            match c {
                Command::SetWindowWorkspace { window_id, workspace_id } if *window_id == w.id => {
                    w.active_workspace = Some(workspace_id.clone())
                }
                _ => {}
            }
            for t in w.tabs.iter_mut() {
                match c {
                    Command::ShowTabs { tab_ids } if tab_ids.contains(&t.id) => t.hidden = false,
                    Command::HideTabs { tab_ids } if tab_ids.contains(&t.id) => t.hidden = true,
                    Command::SetTabWorkspace { tab_id, workspace_id } if *tab_id == t.id => {
                        t.workspace = Some(workspace_id.clone())
                    }
                    _ => {}
                }
            }
        }
    }
}
