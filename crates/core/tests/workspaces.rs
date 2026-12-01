mod common;
use common::*;
use serde_json::json;
use workspaces_core::model::{Rgb, Settings};
use workspaces_core::protocol::{Command, Event, ImportEntry, UiAction};
use workspaces_core::Engine;

const MIN: f64 = 60_000.0;

/// a, b, c. Window 1 on b: 20 (active), 21. a: 10, 11 hidden. c: 30 hidden.
fn setup() -> Engine {
    let mut e = Engine::new();
    init(
        &mut e,
        Some(persisted(&[("a", "#5b8def"), ("b", "#e8743b"), ("c", "#2eb67d")])),
        vec![window(
            1,
            Some("b"),
            vec![
                hidden(tab(10, 1, Some("a"))),
                hidden(tab(11, 1, Some("a"))),
                with_active(tab(20, 1, Some("b"))),
                tab(21, 1, Some("b")),
                hidden(tab(30, 1, Some("c"))),
            ],
        )],
    );
    e
}

fn order(e: &Engine) -> Vec<String> {
    e.state().workspaces.iter().map(|w| w.id.0.clone()).collect()
}
fn persists(c: &[Command]) -> bool {
    has(c, |c| matches!(c, Command::Persist { .. }))
}

#[test]
fn create_appends_persists_and_switches_creating_window() {
    let mut e = setup();
    let c = act(&mut e, UiAction::Create { window_id: 1, id: "d".into(), name: "Empresa D".into(), color: Rgb::new(1, 2, 3), icon: Some("🚀".into()) });
    assert_eq!(order(&e), ["a", "b", "c", "d"]);
    assert!(persists(&c));
    assert!(has(&c, |c| matches!(c, Command::SetWindowWorkspace { window_id: 1, workspace_id } if workspace_id.0 == "d")));
    assert!(has(&c, |c| matches!(c, Command::CreateTab { window_id: 1 })));
    let w = &e.state().workspaces[3];
    assert_eq!((w.name.as_str(), w.icon.as_deref()), ("Empresa D", Some("🚀")));
}

#[test]
fn create_with_existing_id_is_ignored() {
    let mut e = setup();
    assert!(act(&mut e, UiAction::Create { window_id: 1, id: "a".into(), name: "x".into(), color: Rgb::new(0, 0, 0), icon: None }).is_empty());
}

#[test]
fn rename_recolor_seticon_persist_and_render() {
    let mut e = setup();
    let c = act(&mut e, UiAction::Rename { id: "a".into(), name: "  Empresa A ".into() });
    assert!(persists(&c) && has(&c, |c| matches!(c, Command::Render)));
    assert_eq!(e.state().workspaces[0].name, "Empresa A");
    assert!(act(&mut e, UiAction::Rename { id: "a".into(), name: "   ".into() }).is_empty());

    let c = act(&mut e, UiAction::Recolor { id: "a".into(), color: Rgb::new(255, 0, 0) });
    assert!(persists(&c));
    assert!(!has(&c, |c| matches!(c, Command::ApplyTheme { .. })), "a is not active anywhere");
    let c = act(&mut e, UiAction::Recolor { id: "b".into(), color: Rgb::new(0, 255, 0) });
    assert!(has(&c, |c| matches!(c, Command::ApplyTheme { window_id: 1, colors } if colors.tab_line == "#00ff00")));
    assert!(has(&c, |c| matches!(c, Command::SetActionIcon { window_id: 1, color, .. } if color == "#00ff00")));

    let c = act(&mut e, UiAction::SetIcon { id: "b".into(), icon: Some("🏠".into()) });
    assert!(persists(&c));
    assert_eq!(e.state().workspaces[1].icon.as_deref(), Some("🏠"));
}

#[test]
fn cannot_delete_last_workspace() {
    let mut e = Engine::new();
    init(&mut e, Some(persisted(&[("a", "#5b8def")])), vec![window(1, Some("a"), vec![with_active(tab(10, 1, Some("a")))])]);
    assert!(act(&mut e, UiAction::Delete { id: "a".into() }).is_empty());
}

#[test]
fn delete_active_switches_to_next_then_closes_tabs() {
    let mut e = setup();
    let c = act(&mut e, UiAction::Delete { id: "b".into() });
    let sw = pos(&c, |c| matches!(c, Command::SetWindowWorkspace { workspace_id, .. } if workspace_id.0 == "c"));
    let close = pos(&c, |c| matches!(c, Command::CloseTabs { tab_ids } if *tab_ids == vec![20, 21]));
    assert!(sw < close);
    assert_eq!(order(&e), ["a", "c"]);
    assert!(persists(&c));
    assert!(!e.state().tabs.contains_key(&20));
}

#[test]
fn delete_last_in_order_switches_to_previous() {
    let mut e = setup();
    act(&mut e, UiAction::Switch { window_id: 1, workspace_id: "c".into() });
    act(&mut e, UiAction::Delete { id: "c".into() });
    assert_eq!(active_of(&e, 1).as_deref(), Some("b"));
}

#[test]
fn delete_inactive_only_closes_its_tabs() {
    let mut e = setup();
    let c = act(&mut e, UiAction::Delete { id: "a".into() });
    assert!(has(&c, |c| matches!(c, Command::CloseTabs { tab_ids } if *tab_ids == vec![10, 11])));
    assert!(!has(&c, |c| matches!(c, Command::SetWindowWorkspace { .. })));
}

#[test]
fn reorder_moves_and_persists() {
    let mut e = setup();
    let c = act(&mut e, UiAction::Reorder { id: "c".into(), to_index: 0 });
    assert_eq!(order(&e), ["c", "a", "b"]);
    assert!(persists(&c));
    act(&mut e, UiAction::Reorder { id: "c".into(), to_index: 99 });
    assert_eq!(order(&e), ["a", "b", "c"]);
}

#[test]
fn move_active_tab_to_other_workspace_activates_neighbor_then_hides() {
    let mut e = setup();
    let c = act(&mut e, UiAction::MoveTab { tab_id: 20, workspace_id: "a".into() });
    let set_ws = pos(&c, |c| matches!(c, Command::SetTabWorkspace { tab_id: 20, workspace_id } if workspace_id.0 == "a"));
    let activate = pos(&c, |c| matches!(c, Command::ActivateTab { tab_id: 21 }));
    let hide = pos(&c, |c| matches!(c, Command::HideTabs { tab_ids } if *tab_ids == vec![20]));
    assert!(set_ws < hide && activate < hide);
    assert_eq!(ws_of(&e, 20).as_deref(), Some("a"));
}

#[test]
fn move_only_tab_creates_replacement() {
    let mut e = setup();
    act(&mut e, UiAction::MoveTab { tab_id: 21, workspace_id: "a".into() });
    let c = act(&mut e, UiAction::MoveTab { tab_id: 20, workspace_id: "a".into() });
    let create = pos(&c, |c| matches!(c, Command::CreateTab { window_id: 1 }));
    let hide = pos(&c, |c| matches!(c, Command::HideTabs { .. }));
    assert!(create < hide);
}

#[test]
fn move_hidden_tab_into_active_workspace_shows_it() {
    let mut e = setup();
    let c = act(&mut e, UiAction::MoveTab { tab_id: 30, workspace_id: "b".into() });
    assert_eq!(shown(&c), set([30]));
}

#[test]
fn import_windows_creates_workspaces_and_moves_tabs() {
    let mut e = Engine::new();
    init(
        &mut e,
        Some(persisted(&[("a", "#5b8def")])),
        vec![
            window(1, Some("a"), vec![with_active(tab(10, 1, Some("a")))]),
            window(2, Some("a"), vec![with_active(tab(30, 2, Some("a"))), tab(31, 2, Some("a")), pinned(tab(32, 2, None))]),
        ],
    );
    let c = act(&mut e, UiAction::ImportWindows { target_window_id: 1, entries: vec![ImportEntry { window_id: 2, id: "w2".into(), name: "Janela 2".into() }] });
    let w = &e.state().workspaces[1];
    assert_eq!((w.id.0.as_str(), w.name.as_str()), ("w2", "Janela 2"));
    // import colors cycle from index workspaces.len() before the import (1) → "#E8743B"
    assert_eq!(w.color.to_hex(), "#e8743b");
    assert!(has(&c, |c| matches!(c, Command::SetTabWorkspace { tab_id: 30, workspace_id } if workspace_id.0 == "w2")));
    let mv = pos(&c, |c| matches!(c, Command::MoveTabsToWindow { tab_ids, window_id: 1 } if *tab_ids == vec![30, 31]));
    let hide = pos(&c, |c| matches!(c, Command::HideTabs { tab_ids } if *tab_ids == vec![30, 31]));
    assert!(mv < hide);
    assert!(persists(&c));
    assert_eq!(e.state().tabs[&30].window_id, 1);
}

#[test]
fn import_skips_pinned_tabs() {
    let mut e = Engine::new();
    init(
        &mut e,
        Some(persisted(&[("a", "#5b8def")])),
        vec![
            window(1, Some("a"), vec![with_active(tab(10, 1, Some("a")))]),
            window(2, Some("a"), vec![with_active(tab(30, 2, Some("a"))), pinned(tab(32, 2, None))]),
        ],
    );
    let c = act(&mut e, UiAction::ImportWindows { target_window_id: 1, entries: vec![ImportEntry { window_id: 2, id: "w2".into(), name: "Janela 2".into() }] });
    assert!(!has(&c, |c| matches!(c, Command::MoveTabsToWindow { tab_ids, .. } if tab_ids.contains(&32))));
    assert_eq!(e.state().tabs[&32].window_id, 2);
}

#[test]
fn disabling_tint_resets_theme_on_all_windows() {
    let mut e = setup();
    let c = act(&mut e, UiAction::SetSettings { settings: Settings { tint_enabled: false, discard_after_minutes: 15 } });
    assert!(has(&c, |c| matches!(c, Command::ResetTheme { window_id: 1 })));
    assert!(persists(&c));
    let c = act(&mut e, UiAction::SetSettings { settings: Settings { tint_enabled: true, discard_after_minutes: 30 } });
    assert!(has(&c, |c| matches!(c, Command::ApplyTheme { window_id: 1, .. })));
    assert_eq!(e.state().settings.discard_after_minutes, 30);
}

#[test]
fn tick_discards_only_idle_hidden_tabs() {
    let mut e = Engine::new();
    init(
        &mut e,
        Some(persisted(&[("a", "#5b8def"), ("b", "#e8743b")])),
        vec![window(
            1,
            Some("a"),
            vec![
                with_active(accessed(tab(10, 1, Some("a")), 0.0)), // visible + active
                accessed(tab(11, 1, Some("a")), 0.0),              // visible
                hidden(accessed(tab(20, 1, Some("b")), 0.0)),      // idle hidden → discard
                hidden(accessed(tab(21, 1, Some("b")), T0)),       // recently used
                {
                    let mut t = hidden(accessed(tab(22, 1, Some("b")), 0.0));
                    t.audible = true;
                    t
                },
                {
                    let mut t = hidden(accessed(tab(23, 1, Some("b")), 0.0));
                    t.discarded = true;
                    t
                },
            ],
        )],
    );
    let c = ev_at(&mut e, T0 + 14.0 * MIN, Event::Tick);
    assert!(has(&c, |c| matches!(c, Command::DiscardTabs { tab_ids } if *tab_ids == vec![20])), "{c:#?}");
    let c = ev_at(&mut e, T0 + 15.0 * MIN, Event::Tick);
    assert!(has(&c, |c| matches!(c, Command::DiscardTabs { tab_ids } if *tab_ids == vec![21])), "{c:#?}");
    assert!(e.state().tabs[&20].discarded);
    assert!(ev_at(&mut e, T0 + 16.0 * MIN, Event::Tick).is_empty(), "already discarded");

    let mut e = Engine::new();
    let raw = persisted_with(&[("a", "#5b8def"), ("b", "#e8743b")], json!({"tintEnabled": true, "discardAfterMinutes": 0}));
    init(&mut e, Some(raw), vec![window(1, Some("a"), vec![with_active(tab(10, 1, Some("a"))), hidden(accessed(tab(20, 1, Some("b")), 0.0))])]);
    assert!(ev_at(&mut e, T0 * 10.0, Event::Tick).is_empty());
}

#[test]
fn view_reports_counts_active_and_first_run() {
    let mut e = setup();
    ev(&mut e, Event::TabCreated { tab: with_active(tab(90, 2, Some("a"))) });
    let v = e.view(1);
    assert_eq!(v.active_id.as_ref().map(|w| w.0.as_str()), Some("b"));
    assert!(!v.first_run);
    assert_eq!(v.other_window_count, 1);
    let names: Vec<_> = v.workspaces.iter().map(|w| (w.id.0.as_str(), w.tab_count, w.is_active)).collect();
    assert_eq!(names, [("a", 2, false), ("b", 2, true), ("c", 1, false)]);
    assert_eq!(v.workspaces[1].color, "#e8743b");
    assert!(v.workspaces[1].tabs.iter().any(|t| t.id == 20 && t.active));
}

#[test]
fn dismiss_onboarding_persists() {
    let mut e = Engine::new();
    init_fresh(&mut e, "p", vec![window(1, None, vec![with_active(tab(10, 1, None))])]);
    let c = act(&mut e, UiAction::DismissOnboarding);
    assert!(has(&c, |c| matches!(c, Command::Persist { state } if state.onboarding_done)));
    assert!(!e.view(1).first_run);
}

#[test]
fn focus_tab_in_other_workspace_switches_and_activates() {
    let mut e = setup();
    let c = act(&mut e, UiAction::FocusTab { window_id: 1, tab_id: 11 });
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    let activate = pos(&c, |c| matches!(c, Command::ActivateTab { tab_id: 11 }));
    let hide = pos(&c, |c| matches!(c, Command::HideTabs { .. }));
    assert!(activate < hide);
    let c = act(&mut e, UiAction::FocusTab { window_id: 1, tab_id: 10 });
    assert!(has(&c, |c| matches!(c, Command::ActivateTab { tab_id: 10 })));
}
