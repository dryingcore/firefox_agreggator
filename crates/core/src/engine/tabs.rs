//! Workspace switching and the tab/window lifecycle.

use crate::model::{TabId, WindowId, WorkspaceId};
use crate::protocol::{Command, TabSnapshot};

use super::Engine;

/// After the active workspace loses its last tab, foreign activations within
/// this window (ms) are treated as Firefox picking a fallback tab, not as the
/// user switching.
pub const GRACE_MS: f64 = 1000.0;

#[derive(Debug, Clone, Copy)]
enum Activation {
    /// Leave activation to the browser (the switch was caused by an activation).
    None,
    /// The target workspace's most recently used tab.
    MostRecent,
    Tab(TabId),
}

impl Engine {
    /// Switches `window` to `ws`. Order: record, show target, activate (or
    /// create), hide previous — so the window never runs out of visible tabs.
    pub(crate) fn switch(&mut self, window: WindowId, ws: &WorkspaceId, activate: bool) -> Vec<Command> {
        self.switch_with(window, ws, if activate { Activation::MostRecent } else { Activation::None })
    }

    /// Switches and activates a specific tab of the target workspace.
    pub(crate) fn switch_activating(&mut self, window: WindowId, ws: &WorkspaceId, tab: Option<TabId>) -> Vec<Command> {
        match tab {
            Some(t) => self.switch_with(window, ws, Activation::Tab(t)),
            None => self.switch(window, ws, true),
        }
    }

    fn switch_with(&mut self, window: WindowId, ws: &WorkspaceId, activation: Activation) -> Vec<Command> {
        if !self.s.has_workspace(ws) || self.s.active_by_window.get(&window) == Some(ws) {
            return Vec::new();
        }
        let previous = self.s.active_by_window.insert(window, ws.clone());
        let mut cmds = vec![Command::SetWindowWorkspace { window_id: window, workspace_id: ws.clone() }];

        let target = self.tabs_in(window, ws);
        let to_show: Vec<TabId> = target.iter().copied().filter(|id| self.s.tabs[id].hidden).collect();
        if !to_show.is_empty() {
            self.set_hidden(&to_show, false);
            cmds.push(Command::ShowTabs { tab_ids: to_show });
        }
        if target.is_empty() {
            cmds.push(Command::CreateTab { window_id: window });
        } else {
            let chosen = match activation {
                Activation::None => None,
                Activation::Tab(t) if target.contains(&t) => Some(t),
                Activation::Tab(_) | Activation::MostRecent => target
                    .iter()
                    .copied()
                    .max_by(|a, b| self.s.tabs[a].last_accessed.total_cmp(&self.s.tabs[b].last_accessed)),
            };
            if let Some(best) = chosen {
                self.mark_active(window, best);
                cmds.push(Command::ActivateTab { tab_id: best });
            }
        }
        if let Some(prev) = previous {
            let to_hide: Vec<TabId> =
                self.tabs_in(window, &prev).into_iter().filter(|id| !self.s.tabs[id].hidden).collect();
            if !to_hide.is_empty() {
                self.set_hidden(&to_hide, true);
                cmds.push(Command::HideTabs { tab_ids: to_hide });
            }
        }
        cmds.extend(self.theme_cmds(window));
        cmds.push(Command::Render);
        cmds
    }

    pub(crate) fn switch_index(&mut self, window: WindowId, index: usize) -> Vec<Command> {
        match self.s.workspaces.get(index) {
            Some(w) => {
                let id = w.id.clone();
                self.switch(window, &id, true)
            }
            None => Vec::new(),
        }
    }

    pub(crate) fn switch_relative(&mut self, window: WindowId, delta: i32) -> Vec<Command> {
        let n = self.s.workspaces.len() as i64;
        let current = self
            .s
            .active_by_window
            .get(&window)
            .and_then(|id| self.s.workspaces.iter().position(|w| &w.id == id))
            .unwrap_or(0) as i64;
        let next = (current + delta as i64).rem_euclid(n) as usize;
        self.switch_index(window, next)
    }

    pub(crate) fn set_hidden(&mut self, ids: &[TabId], hidden: bool) {
        for id in ids {
            if let Some(t) = self.s.tabs.get_mut(id) {
                t.hidden = hidden;
            }
        }
    }

    pub(crate) fn mark_active(&mut self, window: WindowId, tab: TabId) {
        let now = self.now;
        for t in self.s.tabs.values_mut().filter(|t| t.window_id == window) {
            t.active = t.id == tab;
            if t.active {
                t.last_accessed = now;
            }
        }
    }

    /// Workspace a brand-new window starts on.
    fn default_workspace_for_new_window(&self) -> WorkspaceId {
        self.s
            .last_focused_window
            .and_then(|w| self.s.active_by_window.get(&w))
            .cloned()
            .unwrap_or_else(|| self.s.workspaces[0].id.clone())
    }

    /// Registers `ws` as the active workspace of a window seen for the first time.
    fn adopt_window(&mut self, window: WindowId, ws: WorkspaceId, cmds: &mut Vec<Command>) {
        self.s.active_by_window.insert(window, ws.clone());
        cmds.push(Command::SetWindowWorkspace { window_id: window, workspace_id: ws });
        cmds.extend(self.theme_cmds(window));
    }

    /// `window` just lost a tab of workspace `lost` (closed or dragged away).
    /// If that emptied the window's workspace, keep the user there: undo a
    /// fallback switch Firefox already caused, or refill with a new tab and
    /// ignore the fallback activation that is about to come.
    fn keep_workspace_after_loss(&mut self, window: WindowId, lost: Option<&WorkspaceId>, cmds: &mut Vec<Command>) {
        if let Some((prev_ws, at)) = self.s.pending_return.remove(&window) {
            if lost == Some(&prev_ws) && self.now - at < GRACE_MS && self.tabs_in(window, &prev_ws).is_empty() {
                self.s.suppress_switch_until.insert(window, self.now + GRACE_MS);
                cmds.extend(self.switch(window, &prev_ws, false));
                return;
            }
        }
        let Some(active) = self.s.active_by_window.get(&window).cloned() else { return };
        if lost == Some(&active) && self.tabs_in(window, &active).is_empty() {
            self.s.suppress_switch_until.insert(window, self.now + GRACE_MS);
            cmds.push(Command::CreateTab { window_id: window });
        }
    }

    /// Hides visible tabs of other workspaces left in `window` (e.g. a tab
    /// Firefox selected as fallback while the event page was asleep).
    fn hide_strays(&mut self, window: WindowId, keep: TabId, cmds: &mut Vec<Command>) {
        let Some(active) = self.s.active_by_window.get(&window) else { return };
        let strays: Vec<TabId> = self
            .s
            .tabs
            .values()
            .filter(|t| t.window_id == window && t.id != keep && !t.pinned && !t.hidden && t.workspace.as_ref() != Some(active))
            .map(|t| t.id)
            .collect();
        if !strays.is_empty() {
            self.set_hidden(&strays, true);
            cmds.push(Command::HideTabs { tab_ids: strays });
        }
    }

    pub(crate) fn on_tab_created(&mut self, snap: TabSnapshot) -> Vec<Command> {
        let mut cmds = Vec::new();
        let window = snap.window_id;
        let session_ws = snap.workspace.clone().filter(|id| self.s.has_workspace(id));
        let opener_ws = snap
            .opener_tab_id
            .and_then(|o| self.s.tabs.get(&o))
            .filter(|t| !t.pinned)
            .and_then(|t| t.workspace.clone());
        let mut t = snap.into_info();

        if !self.s.active_by_window.contains_key(&window) {
            let ws = session_ws
                .clone()
                .or_else(|| opener_ws.clone())
                .unwrap_or_else(|| self.default_workspace_for_new_window());
            self.adopt_window(window, ws, &mut cmds);
        }
        let window_ws = self.s.active_by_window[&window].clone();

        if t.pinned {
            t.workspace = None;
            let id = t.id;
            self.s.tabs.insert(id, t);
            cmds.push(Command::Render);
            return cmds;
        }

        let ws = session_ws.clone().or(opener_ws).unwrap_or_else(|| window_ws.clone());
        if session_ws.as_ref() != Some(&ws) {
            cmds.push(Command::SetTabWorkspace { tab_id: t.id, workspace_id: ws.clone() });
        }
        t.workspace = Some(ws.clone());
        let (id, active) = (t.id, t.active);
        self.s.tabs.insert(id, t);

        if ws != window_ws {
            if active {
                // e.g. "undo close tab" of a tab from another workspace: follow it.
                cmds.extend(self.switch(window, &ws, false));
                self.mark_active(window, id);
                return cmds;
            }
            self.set_hidden(&[id], true);
            cmds.push(Command::HideTabs { tab_ids: vec![id] });
        } else if active {
            self.mark_active(window, id);
            self.hide_strays(window, id, &mut cmds);
        }
        cmds.push(Command::Render);
        cmds
    }

    pub(crate) fn on_tab_removed(&mut self, tab: TabId, window: WindowId, window_closing: bool) -> Vec<Command> {
        let Some(t) = self.s.tabs.remove(&tab) else { return Vec::new() };
        if window_closing {
            return vec![Command::Render];
        }
        let mut cmds = Vec::new();
        self.keep_workspace_after_loss(window, t.workspace.as_ref(), &mut cmds);
        if !matches!(cmds.last(), Some(Command::Render)) {
            cmds.push(Command::Render);
        }
        cmds
    }

    pub(crate) fn on_tab_activated(&mut self, tab: TabId, window: WindowId) -> Vec<Command> {
        let Some(t) = self.s.tabs.get(&tab) else { return Vec::new() };
        let tab_ws = if t.pinned { None } else { t.workspace.clone() };
        let current = self.s.active_by_window.get(&window).cloned();

        match tab_ws {
            Some(ws) if Some(&ws) != current.as_ref() => {
                let suppressed = self.s.suppress_switch_until.get(&window).is_some_and(|until| self.now < *until);
                if suppressed {
                    self.set_hidden(&[tab], true);
                    return vec![Command::HideTabs { tab_ids: vec![tab] }, Command::Render];
                }
                if let Some(prev) = current {
                    self.s.pending_return.insert(window, (prev, self.now));
                }
                self.mark_active(window, tab);
                self.switch(window, &ws, false)
            }
            _ => {
                self.mark_active(window, tab);
                let mut cmds = Vec::new();
                self.hide_strays(window, tab, &mut cmds);
                cmds.push(Command::Render);
                cmds
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn on_tab_updated(
        &mut self,
        tab: TabId,
        pinned: Option<bool>,
        audible: Option<bool>,
        discarded: Option<bool>,
        hidden: Option<bool>,
        title: Option<String>,
        url: Option<String>,
        fav_icon_url: Option<String>,
    ) -> Vec<Command> {
        let Some(window) = self.s.tabs.get(&tab).map(|t| t.window_id) else { return Vec::new() };
        let active_ws = self.s.active_by_window.get(&window).cloned();
        let mut cmds = Vec::new();
        let t = self.s.tabs.get_mut(&tab).expect("checked");
        if let Some(p) = pinned {
            t.pinned = p;
            if p {
                t.workspace = None;
            } else if let Some(ws) = active_ws {
                t.workspace = Some(ws.clone());
                cmds.push(Command::SetTabWorkspace { tab_id: tab, workspace_id: ws });
            }
        }
        if let Some(v) = audible {
            t.audible = v;
        }
        if let Some(v) = discarded {
            t.discarded = v;
        }
        if let Some(v) = hidden {
            t.hidden = v;
        }
        if let Some(v) = title {
            t.title = v;
        }
        if let Some(v) = url {
            t.url = v;
        }
        if fav_icon_url.is_some() {
            t.fav_icon_url = fav_icon_url;
        }
        cmds.push(Command::Render);
        cmds
    }

    pub(crate) fn on_tab_attached(&mut self, tab: TabId, window: WindowId) -> Vec<Command> {
        if self.s.expected_attach.remove(&tab) {
            // Echo of our own tabs.move (window import): state is already right.
            return Vec::new();
        }
        let Some(t) = self.s.tabs.get_mut(&tab) else { return Vec::new() };
        let old_window = std::mem::replace(&mut t.window_id, window);
        let (pinned, tab_ws, was_hidden) = (t.pinned, t.workspace.clone(), t.hidden);
        let mut cmds = Vec::new();

        if !self.s.active_by_window.contains_key(&window) {
            let ws = tab_ws.clone().unwrap_or_else(|| self.default_workspace_for_new_window());
            self.adopt_window(window, ws, &mut cmds);
        }
        let window_ws = self.s.active_by_window[&window].clone();
        if !pinned && tab_ws.as_ref() != Some(&window_ws) {
            self.s.tabs.get_mut(&tab).expect("checked").workspace = Some(window_ws.clone());
            cmds.push(Command::SetTabWorkspace { tab_id: tab, workspace_id: window_ws });
        }
        if was_hidden {
            self.set_hidden(&[tab], false);
            cmds.push(Command::ShowTabs { tab_ids: vec![tab] });
        }

        // The old window may have lost the last tab of its workspace.
        let old_has_tabs = self.s.tabs.values().any(|t| t.window_id == old_window);
        if old_window != window && old_has_tabs {
            self.keep_workspace_after_loss(old_window, tab_ws.as_ref(), &mut cmds);
        }
        cmds.push(Command::Render);
        cmds
    }

    pub(crate) fn on_window_removed(&mut self, window: WindowId) -> Vec<Command> {
        self.s.active_by_window.remove(&window);
        self.s.suppress_switch_until.remove(&window);
        self.s.pending_return.remove(&window);
        self.s.tabs.retain(|_, t| t.window_id != window);
        if self.s.last_focused_window == Some(window) {
            self.s.last_focused_window = None;
        }
        vec![Command::Render]
    }
}
