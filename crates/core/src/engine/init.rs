//! Startup reconciliation. Runs on every background wake-up, so it must be
//! idempotent: on an already consistent browser it emits no structural command.
//!
//! The snapshot may be taken *after* the event that woke the event page (that
//! event is replayed right after Init). So the stored window workspace wins
//! over whatever tab Firefox happens to have selected, and the selected tab is
//! never hidden here: the replayed event decides what happens to it.

use serde_json::Value;

use crate::model::{Rgb, Settings, State, Workspace, WorkspaceId};
use crate::persist::{load, Loaded, Persisted, CURRENT_VERSION};
use crate::protocol::{Command, WindowSnapshot};

use super::tabs::GRACE_MS;
use super::workspaces::IMPORT_COLORS;
use super::{Engine, DEFAULT_COLOR, DEFAULT_NAME};

/// Best-effort recovery of a state that failed to parse as a whole: keeps
/// every workspace entry that has an id, repairing names and colors.
fn salvage(raw: &Value) -> Option<Persisted> {
    let list = raw.get("workspaces")?.as_array()?;
    let mut workspaces: Vec<Workspace> = Vec::new();
    for (i, item) in list.iter().enumerate() {
        let Some(id) = item.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else { continue };
        if workspaces.iter().any(|w| w.id.0 == id) {
            continue;
        }
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("Recuperado {}", i + 1));
        let color = item
            .get("color")
            .and_then(Value::as_str)
            .and_then(Rgb::from_hex)
            .unwrap_or(IMPORT_COLORS[i % IMPORT_COLORS.len()]);
        let icon = item.get("icon").and_then(Value::as_str).map(str::to_owned);
        workspaces.push(Workspace { id: WorkspaceId(id.to_owned()), name, color, icon });
    }
    if workspaces.is_empty() {
        return None;
    }
    let settings = raw.get("settings").and_then(|s| serde_json::from_value::<Settings>(s.clone()).ok()).unwrap_or_default();
    Some(Persisted { version: CURRENT_VERSION, workspaces, settings, onboarding_done: true })
}

impl Engine {
    pub(crate) fn init(&mut self, persisted: Option<Value>, windows: Vec<WindowSnapshot>, fresh_id: WorkspaceId) -> Vec<Command> {
        let mut cmds = Vec::new();
        let mut must_persist = false;

        let (p, trusted_storage) = match load(persisted) {
            Loaded::Ok(p) => (Some(p), true),
            Loaded::Fresh => (None, false),
            Loaded::Corrupt(raw) => {
                let salvaged = salvage(&raw);
                cmds.push(Command::BackupCorrupt { raw });
                (salvaged, false)
            }
        };
        let mut s = State::default();
        if let Some(p) = p {
            s.workspaces = p.workspaces;
            s.settings = p.settings;
            s.onboarding_done = p.onboarding_done;
        }
        if !trusted_storage {
            must_persist = true;
            // Storage is missing or damaged, but tabs still carry their
            // workspace ids in session values: rebuild those workspaces
            // instead of merging every tab into one.
            let mut n = 0;
            for t in windows.iter().flat_map(|w| &w.tabs).filter(|t| !t.pinned) {
                let Some(id) = &t.workspace else { continue };
                if !s.has_workspace(id) {
                    n += 1;
                    let color = IMPORT_COLORS[s.workspaces.len() % IMPORT_COLORS.len()];
                    s.workspaces.push(Workspace { id: id.clone(), name: format!("Recuperado {n}"), color, icon: None });
                    s.onboarding_done = true;
                }
            }
        }
        if s.workspaces.is_empty() {
            s.workspaces.push(Workspace { id: fresh_id, name: DEFAULT_NAME.into(), color: DEFAULT_COLOR, icon: None });
            must_persist = true;
        }
        self.s = s;

        for w in windows {
            let wid = w.id;
            let stored = w.active_workspace.clone().filter(|id| self.s.has_workspace(id));
            let from_tab = w
                .tabs
                .iter()
                .find(|t| t.active && !t.pinned)
                .and_then(|t| t.workspace.clone())
                .filter(|id| self.s.has_workspace(id));
            let active = stored.clone().or(from_tab).unwrap_or_else(|| self.s.workspaces[0].id.clone());
            if stored.as_ref() != Some(&active) {
                cmds.push(Command::SetWindowWorkspace { window_id: wid, workspace_id: active.clone() });
            }
            self.s.active_by_window.insert(wid, active.clone());

            let mut to_show = Vec::new();
            let mut to_hide = Vec::new();
            for snap in w.tabs {
                let mut t = snap.into_info();
                t.window_id = wid;
                if t.pinned {
                    t.workspace = None;
                    if t.hidden {
                        to_show.push(t.id);
                    }
                } else {
                    if !t.workspace.as_ref().is_some_and(|id| self.s.has_workspace(id)) {
                        t.workspace = Some(active.clone());
                        cmds.push(Command::SetTabWorkspace { tab_id: t.id, workspace_id: active.clone() });
                    }
                    let belongs = t.workspace.as_ref() == Some(&active);
                    if belongs && t.hidden {
                        to_show.push(t.id);
                        t.hidden = false;
                    } else if !belongs && !t.hidden && !t.active {
                        to_hide.push(t.id);
                        t.hidden = true;
                    }
                }
                self.s.tabs.insert(t.id, t);
            }
            if !to_show.is_empty() {
                cmds.push(Command::ShowTabs { tab_ids: to_show });
            }
            if self.tabs_in(wid, &active).is_empty() {
                // The workspace lost its last tab (possibly while we slept):
                // the fallback activation Firefox reports next must not switch.
                self.s.suppress_switch_until.insert(wid, self.now + GRACE_MS);
                cmds.push(Command::CreateTab { window_id: wid });
            }
            if !to_hide.is_empty() {
                cmds.push(Command::HideTabs { tab_ids: to_hide });
            }
            cmds.extend(self.theme_cmds(wid));
        }

        if must_persist {
            cmds.push(self.persist_cmd());
        }
        cmds.push(Command::Render);
        cmds
    }
}
