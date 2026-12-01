//! Workspace management: create/edit/delete/reorder, moving tabs, importing
//! windows, settings and discarding idle hidden tabs.

use crate::model::{Rgb, Settings, TabId, WindowId, Workspace, WorkspaceId};
use crate::protocol::{Command, ImportEntry};

use super::Engine;

pub const IMPORT_COLORS: [Rgb; 6] = [
    Rgb::new(0x5b, 0x8d, 0xef),
    Rgb::new(0xe8, 0x74, 0x3b),
    Rgb::new(0x2e, 0xb6, 0x7d),
    Rgb::new(0xa2, 0x59, 0xff),
    Rgb::new(0xe5, 0x48, 0x4d),
    Rgb::new(0xf5, 0xa5, 0x24),
];

const MINUTE_MS: f64 = 60_000.0;

fn clean_name(name: &str) -> Option<String> {
    let n = name.trim();
    (!n.is_empty()).then(|| n.to_owned())
}

fn clean_icon(icon: Option<String>) -> Option<String> {
    icon.map(|i| i.trim().to_owned()).filter(|i| !i.is_empty())
}

impl Engine {
    fn windows_showing(&self, ws: &WorkspaceId) -> Vec<WindowId> {
        self.s.active_by_window.iter().filter(|(_, a)| *a == ws).map(|(w, _)| *w).collect()
    }

    fn saved(&self, mut cmds: Vec<Command>) -> Vec<Command> {
        cmds.push(self.persist_cmd());
        cmds.push(Command::Render);
        cmds
    }

    pub(crate) fn create(&mut self, window: WindowId, id: WorkspaceId, name: &str, color: Rgb, icon: Option<String>) -> Vec<Command> {
        let Some(name) = clean_name(name) else { return Vec::new() };
        if self.s.has_workspace(&id) {
            return Vec::new();
        }
        self.s.workspaces.push(Workspace { id: id.clone(), name, color, icon: clean_icon(icon) });
        let mut cmds = vec![self.persist_cmd()];
        cmds.extend(self.switch(window, &id, true));
        if !matches!(cmds.last(), Some(Command::Render)) {
            cmds.push(Command::Render);
        }
        cmds
    }

    fn edit(&mut self, id: &WorkspaceId, f: impl FnOnce(&mut Workspace)) -> bool {
        match self.s.workspaces.iter_mut().find(|w| &w.id == id) {
            Some(w) => {
                f(w);
                true
            }
            None => false,
        }
    }

    pub(crate) fn rename(&mut self, id: &WorkspaceId, name: &str) -> Vec<Command> {
        let Some(name) = clean_name(name) else { return Vec::new() };
        if !self.edit(id, |w| w.name = name) {
            return Vec::new();
        }
        // The toolbar title shows the name.
        let cmds = self.windows_showing(id).into_iter().flat_map(|w| self.theme_cmds(w)).collect();
        self.saved(cmds)
    }

    pub(crate) fn recolor(&mut self, id: &WorkspaceId, color: Rgb) -> Vec<Command> {
        if !self.edit(id, |w| w.color = color) {
            return Vec::new();
        }
        let cmds = self.windows_showing(id).into_iter().flat_map(|w| self.theme_cmds(w)).collect();
        self.saved(cmds)
    }

    pub(crate) fn set_icon(&mut self, id: &WorkspaceId, icon: Option<String>) -> Vec<Command> {
        let icon = clean_icon(icon);
        if !self.edit(id, |w| w.icon = icon) {
            return Vec::new();
        }
        self.saved(Vec::new())
    }

    pub(crate) fn delete(&mut self, id: &WorkspaceId) -> Vec<Command> {
        let Some(idx) = self.s.workspaces.iter().position(|w| &w.id == id) else { return Vec::new() };
        if self.s.workspaces.len() <= 1 {
            return Vec::new();
        }
        let neighbor_idx = if idx + 1 < self.s.workspaces.len() { idx + 1 } else { idx - 1 };
        let neighbor = self.s.workspaces[neighbor_idx].id.clone();

        let mut cmds = Vec::new();
        for window in self.windows_showing(id) {
            cmds.extend(self.switch(window, &neighbor, true));
        }
        let to_close: Vec<TabId> =
            self.s.tabs.values().filter(|t| !t.pinned && t.workspace.as_ref() == Some(id)).map(|t| t.id).collect();
        if !to_close.is_empty() {
            for t in &to_close {
                self.s.tabs.remove(t);
            }
            cmds.push(Command::CloseTabs { tab_ids: to_close });
        }
        self.s.workspaces.remove(idx);
        cmds.retain(|c| !matches!(c, Command::Render));
        self.saved(cmds)
    }

    pub(crate) fn reorder(&mut self, id: &WorkspaceId, to_index: usize) -> Vec<Command> {
        let Some(idx) = self.s.workspaces.iter().position(|w| &w.id == id) else { return Vec::new() };
        let w = self.s.workspaces.remove(idx);
        let to = to_index.min(self.s.workspaces.len());
        self.s.workspaces.insert(to, w);
        self.saved(Vec::new())
    }

    pub(crate) fn move_tab(&mut self, tab: TabId, ws: &WorkspaceId) -> Vec<Command> {
        let Some(t) = self.s.tabs.get(&tab) else { return Vec::new() };
        if t.pinned || !self.s.has_workspace(ws) || t.workspace.as_ref() == Some(ws) {
            return Vec::new();
        }
        let (window, was_hidden, was_active) = (t.window_id, t.hidden, t.active);
        let window_ws = self.s.active_by_window.get(&window).cloned();
        self.s.tabs.get_mut(&tab).expect("checked").workspace = Some(ws.clone());
        let mut cmds = vec![Command::SetTabWorkspace { tab_id: tab, workspace_id: ws.clone() }];

        if window_ws.as_ref() == Some(ws) {
            if was_hidden {
                self.set_hidden(&[tab], false);
                cmds.push(Command::ShowTabs { tab_ids: vec![tab] });
            }
        } else if !was_hidden {
            if was_active {
                let remaining = window_ws.map(|a| self.tabs_in(window, &a)).unwrap_or_default();
                match remaining
                    .iter()
                    .max_by(|a, b| self.s.tabs[a].last_accessed.total_cmp(&self.s.tabs[b].last_accessed))
                {
                    Some(&best) => {
                        self.mark_active(window, best);
                        cmds.push(Command::ActivateTab { tab_id: best });
                    }
                    None => cmds.push(Command::CreateTab { window_id: window }),
                }
            }
            self.set_hidden(&[tab], true);
            cmds.push(Command::HideTabs { tab_ids: vec![tab] });
        }
        cmds.push(Command::Render);
        cmds
    }

    pub(crate) fn focus_tab(&mut self, window: WindowId, tab: TabId) -> Vec<Command> {
        let Some(t) = self.s.tabs.get(&tab) else { return Vec::new() };
        if t.window_id != window {
            return Vec::new();
        }
        match t.workspace.clone() {
            Some(ws) if !t.pinned && self.s.active_by_window.get(&window) != Some(&ws) => {
                self.switch_activating(window, &ws, Some(tab))
            }
            _ => {
                self.mark_active(window, tab);
                vec![Command::ActivateTab { tab_id: tab }, Command::Render]
            }
        }
    }

    pub(crate) fn import_windows(&mut self, target: WindowId, entries: Vec<ImportEntry>) -> Vec<Command> {
        let start = self.s.workspaces.len();
        let mut cmds = Vec::new();
        let mut imported = 0usize;
        for entry in entries {
            if entry.window_id == target || self.s.has_workspace(&entry.id) {
                continue;
            }
            let Some(name) = clean_name(&entry.name) else { continue };
            let color = IMPORT_COLORS[(start + imported) % IMPORT_COLORS.len()];
            imported += 1;
            self.s.workspaces.push(Workspace { id: entry.id.clone(), name, color, icon: None });

            let ids: Vec<TabId> =
                self.s.tabs.values().filter(|t| t.window_id == entry.window_id && !t.pinned).map(|t| t.id).collect();
            for id in &ids {
                let t = self.s.tabs.get_mut(id).expect("listed");
                t.workspace = Some(entry.id.clone());
                t.window_id = target;
                t.active = false;
                cmds.push(Command::SetTabWorkspace { tab_id: *id, workspace_id: entry.id.clone() });
            }
            if !ids.is_empty() {
                self.s.expected_attach.extend(ids.iter().copied());
                cmds.push(Command::MoveTabsToWindow { tab_ids: ids.clone(), window_id: target });
                self.set_hidden(&ids, true);
                cmds.push(Command::HideTabs { tab_ids: ids });
            }
        }
        if imported == 0 {
            return Vec::new();
        }
        self.saved(cmds)
    }

    pub(crate) fn set_settings(&mut self, settings: Settings) -> Vec<Command> {
        let tint_changed = settings.tint_enabled != self.s.settings.tint_enabled;
        self.s.settings = settings;
        let mut cmds = Vec::new();
        if tint_changed {
            let windows: Vec<WindowId> = self.s.active_by_window.keys().copied().collect();
            for w in windows {
                cmds.extend(self.theme_cmds(w));
            }
        }
        self.saved(cmds)
    }

    pub(crate) fn dismiss_onboarding(&mut self) -> Vec<Command> {
        self.s.onboarding_done = true;
        self.saved(Vec::new())
    }

    pub(crate) fn tick(&mut self) -> Vec<Command> {
        let minutes = self.s.settings.discard_after_minutes;
        if minutes == 0 {
            return Vec::new();
        }
        let limit = minutes as f64 * MINUTE_MS;
        let now = self.now;
        let ids: Vec<TabId> = self
            .s
            .tabs
            .values()
            .filter(|t| t.hidden && !t.discarded && !t.audible && !t.active && !t.pinned)
            .filter(|t| now - t.last_accessed >= limit)
            .map(|t| t.id)
            .collect();
        if ids.is_empty() {
            return Vec::new();
        }
        for id in &ids {
            self.s.tabs.get_mut(id).expect("listed").discarded = true;
        }
        vec![Command::DiscardTabs { tab_ids: ids }, Command::Render]
    }
}
