//! The engine: owns the state, turns events into commands. Never touches the browser.

mod init;
mod tabs;
mod workspaces;

use std::collections::BTreeSet;

use crate::model::{Rgb, State, TabId, WindowId, WorkspaceId};
use crate::persist::{Persisted, CURRENT_VERSION};
use crate::protocol::{Command, Envelope, Event, UiAction};
use crate::theme::palette;
use crate::view::{TabView, View, WorkspaceView};

pub const DEFAULT_NAME: &str = "Pessoal";
pub const DEFAULT_COLOR: Rgb = Rgb::new(0x7c, 0x5c, 0xff);

#[derive(Debug, Default)]
pub struct Engine {
    pub(crate) s: State,
    pub(crate) now: f64,
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> &State {
        &self.s
    }

    pub fn handle(&mut self, env: Envelope) -> Vec<Command> {
        self.now = env.now_ms;
        match env.event {
            Event::Init { persisted, windows, fresh_id } => self.init(persisted, windows, fresh_id),
            // Before the first Init there is nothing to reconcile against.
            _ if self.s.workspaces.is_empty() => Vec::new(),
            Event::TabCreated { tab } => self.on_tab_created(tab),
            Event::TabRemoved { tab_id, window_id, window_closing } => {
                self.on_tab_removed(tab_id, window_id, window_closing)
            }
            Event::TabActivated { tab_id, window_id } => self.on_tab_activated(tab_id, window_id),
            Event::TabUpdated { tab_id, pinned, audible, discarded, hidden, title, url, fav_icon_url } => {
                self.on_tab_updated(tab_id, pinned, audible, discarded, hidden, title, url, fav_icon_url)
            }
            Event::TabAttached { tab_id, window_id } => self.on_tab_attached(tab_id, window_id),
            Event::WindowFocused { window_id } => {
                self.s.last_focused_window = Some(window_id);
                Vec::new()
            }
            Event::WindowRemoved { window_id } => self.on_window_removed(window_id),
            Event::Tick => self.tick(),
            Event::Action { action } => self.on_action(action),
        }
    }

    fn on_action(&mut self, action: UiAction) -> Vec<Command> {
        match action {
            UiAction::Switch { window_id, workspace_id } => self.switch(window_id, &workspace_id, true),
            UiAction::SwitchIndex { window_id, index } => self.switch_index(window_id, index),
            UiAction::SwitchRelative { window_id, delta } => self.switch_relative(window_id, delta),
            UiAction::FocusTab { window_id, tab_id } => self.focus_tab(window_id, tab_id),
            UiAction::Create { window_id, id, name, color, icon } => self.create(window_id, id, &name, color, icon),
            UiAction::Rename { id, name } => self.rename(&id, &name),
            UiAction::Recolor { id, color } => self.recolor(&id, color),
            UiAction::SetIcon { id, icon } => self.set_icon(&id, icon),
            UiAction::Delete { id } => self.delete(&id),
            UiAction::Reorder { id, to_index } => self.reorder(&id, to_index),
            UiAction::MoveTab { tab_id, workspace_id } => self.move_tab(tab_id, &workspace_id),
            UiAction::ImportWindows { target_window_id, entries } => self.import_windows(target_window_id, entries),
            UiAction::SetSettings { settings } => self.set_settings(settings),
            UiAction::DismissOnboarding => self.dismiss_onboarding(),
        }
    }

    pub fn view(&self, window_id: WindowId) -> View {
        let active = self.s.active_by_window.get(&window_id);
        let workspaces = self
            .s
            .workspaces
            .iter()
            .map(|w| {
                let tabs: Vec<TabView> = self
                    .tabs_in(window_id, &w.id)
                    .into_iter()
                    .map(|id| {
                        let t = &self.s.tabs[&id];
                        TabView {
                            id,
                            title: t.title.clone(),
                            url: t.url.clone(),
                            fav_icon_url: t.fav_icon_url.clone(),
                            active: t.active,
                            discarded: t.discarded,
                        }
                    })
                    .collect();
                WorkspaceView {
                    id: w.id.clone(),
                    name: w.name.clone(),
                    color: w.color.to_hex(),
                    icon: w.icon.clone(),
                    tab_count: tabs.len() as u32,
                    is_active: active == Some(&w.id),
                    tabs,
                }
            })
            .collect();
        let other_windows: BTreeSet<WindowId> =
            self.s.tabs.values().map(|t| t.window_id).filter(|w| *w != window_id).collect();
        View {
            window_id,
            active_id: active.cloned(),
            first_run: !self.s.onboarding_done,
            other_window_count: other_windows.len() as u32,
            settings: self.s.settings.clone(),
            workspaces,
        }
    }

    // ---- shared helpers -------------------------------------------------

    /// Non-pinned tabs of `ws` in `window`, ordered by tab id.
    pub(crate) fn tabs_in(&self, window: WindowId, ws: &WorkspaceId) -> Vec<TabId> {
        self.s
            .tabs
            .values()
            .filter(|t| t.window_id == window && !t.pinned && t.workspace.as_ref() == Some(ws))
            .map(|t| t.id)
            .collect()
    }

    /// Theme + toolbar icon for the window's active workspace.
    pub(crate) fn theme_cmds(&self, window: WindowId) -> Vec<Command> {
        let Some(ws) = self.s.active_by_window.get(&window).and_then(|id| self.s.workspace(id)) else {
            return Vec::new();
        };
        let theme = if self.s.settings.tint_enabled {
            Command::ApplyTheme { window_id: window, colors: palette(ws.color) }
        } else {
            Command::ResetTheme { window_id: window }
        };
        vec![theme, Command::SetActionIcon { window_id: window, color: ws.color.to_hex(), title: ws.name.clone() }]
    }

    pub(crate) fn persisted(&self) -> Persisted {
        Persisted {
            version: CURRENT_VERSION,
            workspaces: self.s.workspaces.clone(),
            settings: self.s.settings.clone(),
            onboarding_done: self.s.onboarding_done,
        }
    }

    pub(crate) fn persist_cmd(&self) -> Command {
        Command::Persist { state: self.persisted() }
    }
}
