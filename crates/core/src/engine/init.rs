//! Startup reconciliation. Runs on every background wake-up, so it must be
//! idempotent: on an already consistent browser it emits no structural command.

use crate::model::{State, Workspace, WorkspaceId};
use crate::persist::{load, Loaded};
use crate::protocol::{Command, WindowSnapshot};

use super::{Engine, DEFAULT_COLOR, DEFAULT_NAME};

impl Engine {
    pub(crate) fn init(
        &mut self,
        persisted: Option<serde_json::Value>,
        windows: Vec<WindowSnapshot>,
        fresh_id: WorkspaceId,
    ) -> Vec<Command> {
        let mut cmds = Vec::new();
        let mut must_persist = false;

        let p = match load(persisted) {
            Loaded::Ok(p) => Some(p),
            Loaded::Fresh => None,
            Loaded::Corrupt(raw) => {
                cmds.push(Command::BackupCorrupt { raw });
                None
            }
        };
        let mut s = State::default();
        match p {
            Some(p) => {
                s.workspaces = p.workspaces;
                s.settings = p.settings;
                s.onboarding_done = p.onboarding_done;
            }
            None => must_persist = true,
        }
        if s.workspaces.is_empty() {
            s.workspaces.push(Workspace { id: fresh_id, name: DEFAULT_NAME.into(), color: DEFAULT_COLOR, icon: None });
            must_persist = true;
        }
        self.s = s;

        for w in windows {
            let wid = w.id;
            // Active workspace: the active tab is ground truth, then the stored value, then the first.
            let from_tab = w
                .tabs
                .iter()
                .find(|t| t.active && !t.pinned)
                .and_then(|t| t.workspace.clone())
                .filter(|id| self.s.has_workspace(id));
            let stored = w.active_workspace.clone().filter(|id| self.s.has_workspace(id));
            let active = from_tab.or_else(|| stored.clone()).unwrap_or_else(|| self.s.workspaces[0].id.clone());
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
                    } else if !belongs && !t.hidden {
                        to_hide.push(t.id);
                    }
                }
                self.s.tabs.insert(t.id, t);
            }
            if !to_show.is_empty() {
                cmds.push(Command::ShowTabs { tab_ids: to_show });
            }
            if self.tabs_in(wid, &active).is_empty() {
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
