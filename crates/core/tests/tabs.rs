mod common;
use common::*;
use workspaces_core::protocol::{Command, Event, UiAction};
use workspaces_core::Engine;

/// Workspaces a, b, c (c empty). Window 1 active on a: tabs 10 (active), 11.
/// b: 20 (last accessed 5), 21 (last accessed 9), both hidden.
fn setup() -> Engine {
    let mut e = Engine::new();
    init(
        &mut e,
        Some(persisted(&[("a", "#5b8def"), ("b", "#e8743b"), ("c", "#2eb67d")])),
        vec![window(
            1,
            Some("a"),
            vec![
                with_active(tab(10, 1, Some("a"))),
                tab(11, 1, Some("a")),
                hidden(accessed(tab(20, 1, Some("b")), 5.0)),
                hidden(accessed(tab(21, 1, Some("b")), 9.0)),
            ],
        )],
    );
    e
}

/// Like setup, but a only has tab 10.
fn setup_single() -> Engine {
    let mut e = Engine::new();
    init(
        &mut e,
        Some(persisted(&[("a", "#5b8def"), ("b", "#e8743b")])),
        vec![window(
            1,
            Some("a"),
            vec![with_active(tab(10, 1, Some("a"))), hidden(tab(20, 1, Some("b"))), hidden(tab(21, 1, Some("b")))],
        )],
    );
    e
}

fn switch(win: i32, ws: &str) -> UiAction {
    UiAction::Switch { window_id: win, workspace_id: ws.into() }
}

fn set_ws_to(c: &Command, win: i32, ws: &str) -> bool {
    matches!(c, Command::SetWindowWorkspace { window_id, workspace_id } if *window_id == win && workspace_id.0 == ws)
}

#[test]
fn switch_shows_activates_then_hides_in_order() {
    let mut e = setup();
    let c = act(&mut e, switch(1, "b"));
    let show = pos(&c, |c| matches!(c, Command::ShowTabs { .. }));
    let activate = pos(&c, |c| matches!(c, Command::ActivateTab { tab_id: 21 }));
    let hide = pos(&c, |c| matches!(c, Command::HideTabs { .. }));
    assert!(show < activate && activate < hide);
    assert_eq!(shown(&c), set([20, 21]));
    assert_eq!(hidden_ids(&c), set([10, 11]));
    assert!(has(&c, |c| set_ws_to(c, 1, "b")));
    assert!(has(&c, |c| matches!(c, Command::SetActionIcon { window_id: 1, color, label, title } if color == "#e8743b" && label == "B" && title == "b")));
    assert!(has(&c, |c| matches!(c, Command::SetActionIcon { window_id: 1, .. })));
    assert!(matches!(c.last(), Some(Command::Render)));
    assert_eq!(active_of(&e, 1).as_deref(), Some("b"));
    assert!(e.state().tabs[&10].hidden && !e.state().tabs[&21].hidden);
}

#[test]
fn switch_to_active_is_noop() {
    let mut e = setup();
    assert!(act(&mut e, switch(1, "a")).is_empty());
}

#[test]
fn switch_to_unknown_workspace_is_noop() {
    let mut e = setup();
    assert!(act(&mut e, switch(1, "nope")).is_empty());
}

#[test]
fn switch_to_empty_workspace_creates_tab_before_hiding() {
    let mut e = setup();
    let c = act(&mut e, switch(1, "c"));
    let create = pos(&c, |c| matches!(c, Command::CreateTab { window_id: 1 }));
    let hide = pos(&c, |c| matches!(c, Command::HideTabs { .. }));
    assert!(create < hide);
    assert!(!has(&c, |c| matches!(c, Command::ActivateTab { .. })));
}

#[test]
fn switch_index_and_relative_wrap() {
    let mut e = setup();
    act(&mut e, UiAction::SwitchIndex { window_id: 1, index: 1 });
    assert_eq!(active_of(&e, 1).as_deref(), Some("b"));
    act(&mut e, UiAction::SwitchRelative { window_id: 1, delta: 1 });
    assert_eq!(active_of(&e, 1).as_deref(), Some("c"));
    act(&mut e, UiAction::SwitchRelative { window_id: 1, delta: 1 });
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    act(&mut e, UiAction::SwitchRelative { window_id: 1, delta: -1 });
    assert_eq!(active_of(&e, 1).as_deref(), Some("c"));
    assert!(act(&mut e, UiAction::SwitchIndex { window_id: 1, index: 9 }).is_empty());
}

#[test]
fn new_tab_joins_active_workspace() {
    let mut e = setup();
    let c = ev(&mut e, Event::TabCreated { tab: tab(12, 1, None) });
    assert!(has(&c, |c| matches!(c, Command::SetTabWorkspace { tab_id: 12, workspace_id } if workspace_id.0 == "a")));
    assert!(hidden_ids(&c).is_empty());
    assert_eq!(ws_of(&e, 12).as_deref(), Some("a"));
}

#[test]
fn tab_from_link_inherits_opener_workspace() {
    let mut e = setup();
    let mut t = tab(41, 1, None);
    t.opener_tab_id = Some(20); // opened by a hidden tab of b
    let c = ev(&mut e, Event::TabCreated { tab: t });
    assert_eq!(ws_of(&e, 41).as_deref(), Some("b"));
    assert_eq!(hidden_ids(&c), set([41]));
}

#[test]
fn restored_closed_tab_keeps_its_session_workspace() {
    let mut e = setup();
    let c = ev(&mut e, Event::TabCreated { tab: tab(42, 1, Some("b")) });
    assert_eq!(ws_of(&e, 42).as_deref(), Some("b"));
    assert!(!has(&c, |c| matches!(c, Command::SetTabWorkspace { .. })));
    assert_eq!(hidden_ids(&c), set([42]));
}

#[test]
fn activating_foreign_tab_switches_workspace() {
    let mut e = setup();
    let c = ev(&mut e, Event::TabActivated { tab_id: 20, window_id: 1 });
    assert!(has(&c, |c| set_ws_to(c, 1, "b")));
    assert!(!has(&c, |c| matches!(c, Command::ActivateTab { .. })));
    assert_eq!(hidden_ids(&c), set([10, 11]));
    assert!(shown(&c).contains(&21));
    assert!(has(&c, |c| matches!(c, Command::SetActionIcon { .. })));
}

#[test]
fn activating_own_tab_only_renders() {
    let mut e = setup();
    let c = ev(&mut e, Event::TabActivated { tab_id: 11, window_id: 1 });
    assert_eq!(c, vec![Command::Render]);
    assert!(e.state().tabs[&11].active && !e.state().tabs[&10].active);
}

#[test]
fn closing_last_tab_stays_in_workspace_removed_first() {
    let mut e = setup_single();
    let t = T0 + 10_000.0;
    let c = ev_at(&mut e, t, Event::TabRemoved { tab_id: 10, window_id: 1, window_closing: false });
    assert!(has(&c, |c| matches!(c, Command::CreateTab { window_id: 1 })));
    let c = ev_at(&mut e, t + 50.0, Event::TabActivated { tab_id: 20, window_id: 1 });
    assert_eq!(hidden_ids(&c), set([20]));
    assert!(!has(&c, |c| matches!(c, Command::SetWindowWorkspace { .. })));
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    ev_at(&mut e, t + 60.0, Event::TabCreated { tab: with_active(tab(50, 1, None)) });
    assert_eq!(ws_of(&e, 50).as_deref(), Some("a"));
}

#[test]
fn closing_last_tab_stays_in_workspace_activated_first() {
    let mut e = setup_single();
    let t = T0 + 10_000.0;
    ev_at(&mut e, t, Event::TabActivated { tab_id: 20, window_id: 1 });
    let c = ev_at(&mut e, t, Event::TabRemoved { tab_id: 10, window_id: 1, window_closing: false });
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    assert!(has(&c, |c| set_ws_to(c, 1, "a")));
    assert!(has(&c, |c| matches!(c, Command::CreateTab { window_id: 1 })));
    assert!(e.state().tabs[&20].hidden && e.state().tabs[&21].hidden);
}

#[test]
fn foreign_activation_after_grace_period_switches() {
    let mut e = setup_single();
    let t = T0 + 10_000.0;
    ev_at(&mut e, t, Event::TabRemoved { tab_id: 10, window_id: 1, window_closing: false });
    ev_at(&mut e, t + 5_000.0, Event::TabActivated { tab_id: 20, window_id: 1 });
    assert_eq!(active_of(&e, 1).as_deref(), Some("b"));
}

#[test]
fn pinning_unassigns_and_unpinning_joins_active() {
    let mut e = setup();
    ev(&mut e, Event::TabUpdated { tab_id: 11, pinned: Some(true), audible: None, discarded: None, hidden: None, title: None, url: None, fav_icon_url: None });
    assert_eq!(ws_of(&e, 11), None);
    act(&mut e, switch(1, "b"));
    assert!(!e.state().tabs[&11].hidden, "pinned tab must not be hidden on switch");
    let c = ev(&mut e, Event::TabUpdated { tab_id: 11, pinned: Some(false), audible: None, discarded: None, hidden: None, title: None, url: None, fav_icon_url: None });
    assert!(has(&c, |c| matches!(c, Command::SetTabWorkspace { tab_id: 11, workspace_id } if workspace_id.0 == "b")));
}

#[test]
fn tear_off_new_window_inherits_tab_workspace() {
    let mut e = setup();
    act(&mut e, switch(1, "b")); // 10, 11 hidden now
    act(&mut e, switch(1, "a")); // back: 20, 21 hidden
    let c = ev(&mut e, Event::TabAttached { tab_id: 20, window_id: 2 });
    assert!(has(&c, |c| set_ws_to(c, 2, "b")));
    assert_eq!(shown(&c), set([20]));
    assert!(has(&c, |c| matches!(c, Command::SetActionIcon { window_id: 2, .. })));
    assert_eq!(ws_of(&e, 20).as_deref(), Some("b"));
    assert_eq!(e.state().tabs[&20].window_id, 2);
}

#[test]
fn tear_off_last_visible_tab_refills_old_window() {
    let mut e = setup_single();
    let c = ev(&mut e, Event::TabAttached { tab_id: 10, window_id: 2 });
    assert!(has(&c, |c| matches!(c, Command::CreateTab { window_id: 1 })));
    assert_eq!(active_of(&e, 2).as_deref(), Some("a"));
}

#[test]
fn attach_to_existing_window_adopts_its_workspace() {
    let mut e = setup();
    ev(&mut e, Event::TabCreated { tab: with_active(tab(40, 2, Some("b"))) });
    assert_eq!(active_of(&e, 2).as_deref(), Some("b"));
    let c = ev(&mut e, Event::TabAttached { tab_id: 11, window_id: 2 });
    assert!(has(&c, |c| matches!(c, Command::SetTabWorkspace { tab_id: 11, workspace_id } if workspace_id.0 == "b")));
    assert_eq!(ws_of(&e, 11).as_deref(), Some("b"));
}

#[test]
fn new_window_uses_last_focused_workspace() {
    let mut e = setup();
    act(&mut e, switch(1, "b"));
    ev(&mut e, Event::WindowFocused { window_id: 1 });
    let c = ev(&mut e, Event::TabCreated { tab: with_active(tab(60, 3, None)) });
    assert_eq!(active_of(&e, 3).as_deref(), Some("b"));
    assert!(has(&c, |c| set_ws_to(c, 3, "b")));
    assert!(has(&c, |c| matches!(c, Command::SetTabWorkspace { tab_id: 60, workspace_id } if workspace_id.0 == "b")));
    assert!(has(&c, |c| matches!(c, Command::SetActionIcon { window_id: 3, .. })));
}

#[test]
fn window_closing_removals_do_not_create_tabs() {
    let mut e = setup();
    let mut all = Vec::new();
    for id in [10, 11, 20, 21] {
        all.extend(ev(&mut e, Event::TabRemoved { tab_id: id, window_id: 1, window_closing: true }));
    }
    assert!(!has(&all, |c| matches!(c, Command::CreateTab { .. })));
    ev(&mut e, Event::WindowRemoved { window_id: 1 });
    assert_eq!(active_of(&e, 1), None);
}

#[test]
fn tab_updated_title_renders() {
    let mut e = setup();
    let c = ev(&mut e, Event::TabUpdated { tab_id: 10, pinned: None, audible: None, discarded: None, hidden: None, title: Some("X".into()), url: None, fav_icon_url: None });
    assert_eq!(c, vec![Command::Render]);
    assert_eq!(e.state().tabs[&10].title, "X");
}

#[test]
fn events_for_unknown_tabs_are_ignored() {
    let mut e = setup();
    assert!(ev(&mut e, Event::TabActivated { tab_id: 999, window_id: 1 }).is_empty());
    assert!(ev(&mut e, Event::TabAttached { tab_id: 999, window_id: 1 }).is_empty());
}
