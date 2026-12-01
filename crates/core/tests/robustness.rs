//! Regressions from the final review: echoes of our own moves, event-page
//! wake-ups (snapshot taken *after* the waking event, which is then replayed),
//! tear-off fallbacks and corrupt storage.
mod common;
use common::*;
use serde_json::json;
use workspaces_core::protocol::{Command, Event, ImportEntry, UiAction};
use workspaces_core::Engine;

fn ab() -> serde_json::Value {
    persisted(&[("a", "#5b8def"), ("b", "#e8743b")])
}

// ---- F1: import must survive the onAttached echo of its own tabs.move ----

#[test]
fn import_survives_attach_echo() {
    let mut e = Engine::new();
    init(
        &mut e,
        Some(persisted(&[("a", "#5b8def")])),
        vec![
            window(1, Some("a"), vec![with_active(tab(10, 1, Some("a")))]),
            window(2, Some("a"), vec![with_active(tab(30, 2, Some("a"))), tab(31, 2, Some("a"))]),
        ],
    );
    act(&mut e, UiAction::ImportWindows { target_window_id: 1, entries: vec![ImportEntry { window_id: 2, id: "w2".into(), name: "Janela 2".into() }] });
    let mut echo = Vec::new();
    for id in [30, 31] {
        echo.extend(ev(&mut e, Event::TabAttached { tab_id: id, window_id: 1 }));
    }
    assert!(!has(&echo, |c| matches!(c, Command::SetTabWorkspace { .. } | Command::ShowTabs { .. })), "{echo:#?}");
    assert_eq!(ws_of(&e, 30).as_deref(), Some("w2"));
    assert!(e.state().tabs[&30].hidden);
}

// ---- F2: wake-up Init must not trust a fallback-selected active tab ----

#[test]
fn stored_workspace_wins_over_active_tab() {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, Some("a"), vec![tab(10, 1, Some("a")), with_active(tab(20, 1, Some("b")))])]);
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    assert!(!hidden_ids(&cmds).contains(&20), "the selected tab must never be hidden");
}

#[test]
fn active_tab_decides_when_nothing_stored() {
    let mut e = Engine::new();
    init(&mut e, Some(ab()), vec![window(1, None, vec![tab(10, 1, Some("a")), with_active(tab(20, 1, Some("b")))])]);
    assert_eq!(active_of(&e, 1).as_deref(), Some("b"));
}

/// The user closed the last tab of "a" while the event page slept; Firefox
/// selected (and unhid) tab 20 of "b". Snapshot is taken after that.
fn woke_after_closing_last_tab() -> (Engine, Vec<Command>) {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, Some("a"), vec![with_active(tab(20, 1, Some("b"))), hidden(tab(21, 1, Some("b")))])]);
    (e, cmds)
}

#[test]
fn wake_after_closing_last_tab_stays_in_workspace() {
    let (mut e, cmds) = woke_after_closing_last_tab();
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    assert!(has(&cmds, |c| matches!(c, Command::CreateTab { window_id: 1 })));
    // Replayed events: removal of an unknown tab, then Firefox's fallback activation.
    ev_at(&mut e, T0 + 5.0, Event::TabRemoved { tab_id: 10, window_id: 1, window_closing: false });
    let c = ev_at(&mut e, T0 + 6.0, Event::TabActivated { tab_id: 20, window_id: 1 });
    assert!(!has(&c, |c| matches!(c, Command::SetWindowWorkspace { .. })));
    assert_eq!(hidden_ids(&c), set([20]));
    ev_at(&mut e, T0 + 20.0, Event::TabCreated { tab: with_active(tab(50, 1, None)) });
    assert_eq!(ws_of(&e, 50).as_deref(), Some("a"));
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
}

#[test]
fn activating_own_tab_hides_stray_foreign_tabs() {
    let (mut e, _) = woke_after_closing_last_tab();
    // No replayed activation: our new tab arrives and becomes active.
    let c = ev_at(&mut e, T0 + 20.0, Event::TabCreated { tab: with_active(tab(50, 1, None)) });
    assert_eq!(hidden_ids(&c), set([20]));
    assert!(e.state().tabs[&20].hidden);
}

#[test]
fn wake_after_attach_adopts_tab_into_window_workspace() {
    // Tab 11 of "a" was dragged into window 2 (on "b") while asleep.
    let mut e = Engine::new();
    let cmds = init(
        &mut e,
        Some(ab()),
        vec![
            window(1, Some("a"), vec![with_active(tab(10, 1, Some("a")))]),
            window(2, Some("b"), vec![tab(40, 2, Some("b")), with_active(tab(11, 2, Some("a")))]),
        ],
    );
    assert_eq!(active_of(&e, 2).as_deref(), Some("b"));
    assert!(!hidden_ids(&cmds).contains(&40));
    assert!(!hidden_ids(&cmds).contains(&11));
    let c = ev_at(&mut e, T0 + 5.0, Event::TabAttached { tab_id: 11, window_id: 2 });
    assert!(has(&c, |c| matches!(c, Command::SetTabWorkspace { tab_id: 11, workspace_id } if workspace_id.0 == "b")));
    assert_eq!(ws_of(&e, 11).as_deref(), Some("b"));
}

// ---- F3: tearing off the last visible tab, both event orders ----

fn single() -> Engine {
    let mut e = Engine::new();
    init(&mut e, Some(ab()), vec![window(1, Some("a"), vec![with_active(tab(10, 1, Some("a"))), hidden(tab(20, 1, Some("b"))), hidden(tab(21, 1, Some("b")))])]);
    e
}

#[test]
fn tear_off_last_tab_attach_first_keeps_old_window_workspace() {
    let mut e = single();
    let t = T0 + 10_000.0;
    let c = ev_at(&mut e, t, Event::TabAttached { tab_id: 10, window_id: 2 });
    assert!(has(&c, |c| matches!(c, Command::CreateTab { window_id: 1 })));
    let c = ev_at(&mut e, t + 50.0, Event::TabActivated { tab_id: 20, window_id: 1 });
    assert_eq!(hidden_ids(&c), set([20]));
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
}

#[test]
fn tear_off_last_tab_activation_first_keeps_old_window_workspace() {
    let mut e = single();
    let t = T0 + 10_000.0;
    ev_at(&mut e, t, Event::TabActivated { tab_id: 20, window_id: 1 });
    let c = ev_at(&mut e, t + 5.0, Event::TabAttached { tab_id: 10, window_id: 2 });
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    assert!(has(&c, |c| matches!(c, Command::CreateTab { window_id: 1 })));
    assert!(e.state().tabs[&20].hidden && e.state().tabs[&21].hidden);
}

// ---- F4: corrupt storage must not merge workspaces ----

#[test]
fn one_bad_workspace_entry_does_not_lose_the_others() {
    let raw = json!({"version": 1, "workspaces": [
        {"id": "a", "name": "A", "color": "#5b8def"},
        {"id": "b", "name": "B", "color": "not-a-color"},
        {"bogus": true}
    ], "onboardingDone": true});
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(raw.clone()), vec![window(1, Some("a"), vec![with_active(tab(10, 1, Some("a"))), hidden(tab(20, 1, Some("b")))])]);
    let ids: Vec<_> = e.state().workspaces.iter().map(|w| w.id.0.as_str()).collect();
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(e.state().workspaces[1].name, "B");
    assert!(has(&cmds, |c| matches!(c, Command::BackupCorrupt { raw: r } if *r == raw)));
    assert!(!has(&cmds, |c| matches!(c, Command::SetTabWorkspace { .. })));
    assert!(shown(&cmds).is_empty());
}

#[test]
fn unreadable_storage_recovers_workspaces_from_tabs() {
    let mut e = Engine::new();
    let cmds = init(
        &mut e,
        Some(json!("garbage")),
        vec![window(1, Some("x"), vec![with_active(tab(10, 1, Some("x"))), hidden(tab(20, 1, Some("y"))), tab(30, 1, None)])],
    );
    let ws: Vec<_> = e.state().workspaces.iter().map(|w| (w.id.0.as_str(), w.name.as_str())).collect();
    assert_eq!(ws, [("x", "Recuperado 1"), ("y", "Recuperado 2")]);
    assert_eq!(active_of(&e, 1).as_deref(), Some("x"));
    assert!(!has(&cmds, |c| matches!(c, Command::SetTabWorkspace { tab_id: 10 | 20, .. })));
    assert!(has(&cmds, |c| matches!(c, Command::SetTabWorkspace { tab_id: 30, workspace_id } if workspace_id.0 == "x")));
    assert!(shown(&cmds).is_empty());
    assert!(has(&cmds, |c| matches!(c, Command::Persist { .. })));
}
