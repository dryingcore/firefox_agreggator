mod common;
use common::*;
use serde_json::json;
use workspaces_core::protocol::Command;
use workspaces_core::Engine;

fn ab() -> serde_json::Value {
    persisted(&[("a", "#5b8def"), ("b", "#e8743b")])
}

#[test]
fn first_run_creates_pessoal_with_existing_tabs() {
    let mut e = Engine::new();
    let cmds = init_fresh(&mut e, "ws-new", vec![window(1, None, vec![with_active(tab(10, 1, None)), tab(11, 1, None)])]);
    let ws = &e.state().workspaces;
    assert_eq!(ws.len(), 1);
    assert_eq!(ws[0].name, "Pessoal");
    assert_eq!(ws[0].id.0, "ws-new");
    assert_eq!(ws[0].color.to_hex(), "#7c5cff");
    assert!(has(&cmds, |c| matches!(c, Command::SetTabWorkspace { tab_id: 10, workspace_id } if workspace_id.0 == "ws-new")));
    assert!(has(&cmds, |c| matches!(c, Command::SetTabWorkspace { tab_id: 11, .. })));
    assert!(has(&cmds, |c| matches!(c, Command::Persist { .. })));
    assert!(hidden_ids(&cmds).is_empty());
    assert!(e.view(1).first_run);
}

#[test]
fn restored_tabs_return_to_their_workspace_and_others_hide() {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, Some("a"), vec![with_active(tab(10, 1, Some("a"))), tab(20, 1, Some("b"))])]);
    assert_eq!(hidden_ids(&cmds), set([20]));
    assert!(shown(&cmds).is_empty());
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    assert!(!has(&cmds, |c| matches!(c, Command::Persist { .. })));
    assert!(matches!(cmds.last(), Some(Command::Render)));
}

#[test]
fn hidden_tabs_of_active_workspace_are_shown() {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, Some("a"), vec![with_active(tab(10, 1, Some("a"))), hidden(tab(11, 1, Some("a")))])]);
    assert_eq!(shown(&cmds), set([11]));
}

#[test]
fn active_tab_decides_active_workspace() {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, Some("a"), vec![tab(10, 1, Some("a")), with_active(tab(20, 1, Some("b")))])]);
    assert_eq!(active_of(&e, 1).as_deref(), Some("b"));
    assert!(has(&cmds, |c| matches!(c, Command::SetWindowWorkspace { window_id: 1, workspace_id } if workspace_id.0 == "b")));
    assert_eq!(hidden_ids(&cmds), set([10]));
}

#[test]
fn orphan_or_unknown_workspace_tabs_join_active() {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, Some("b"), vec![with_active(tab(20, 1, Some("b"))), tab(30, 1, Some("gone")), tab(31, 1, None)])]);
    assert!(has(&cmds, |c| matches!(c, Command::SetTabWorkspace { tab_id: 30, workspace_id } if workspace_id.0 == "b")));
    assert!(has(&cmds, |c| matches!(c, Command::SetTabWorkspace { tab_id: 31, workspace_id } if workspace_id.0 == "b")));
    assert_eq!(ws_of(&e, 30).as_deref(), Some("b"));
    assert!(hidden_ids(&cmds).is_empty());
}

#[test]
fn window_without_stored_workspace_uses_first() {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, None, vec![with_active(pinned(tab(5, 1, None))), tab(10, 1, None)])]);
    assert_eq!(active_of(&e, 1).as_deref(), Some("a"));
    assert!(has(&cmds, |c| matches!(c, Command::SetWindowWorkspace { window_id: 1, .. })));
}

#[test]
fn pinned_tabs_never_hidden_nor_assigned() {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, Some("a"), vec![pinned(tab(5, 1, Some("b"))), with_active(tab(10, 1, Some("a")))])]);
    assert!(!hidden_ids(&cmds).contains(&5));
    assert!(!has(&cmds, |c| matches!(c, Command::SetTabWorkspace { tab_id: 5, .. })));
    assert_eq!(ws_of(&e, 5), None);
}

#[test]
fn empty_active_workspace_gets_new_tab() {
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(ab()), vec![window(1, Some("b"), vec![with_active(pinned(tab(5, 1, None))), hidden(tab(10, 1, Some("a")))])]);
    assert!(has(&cmds, |c| matches!(c, Command::CreateTab { window_id: 1 })));
}

#[test]
fn init_applies_theme_and_icon_per_window() {
    let mut e = Engine::new();
    let cmds = init(
        &mut e,
        Some(ab()),
        vec![
            window(1, Some("a"), vec![with_active(tab(10, 1, Some("a")))]),
            window(2, Some("b"), vec![with_active(tab(20, 2, Some("b")))]),
        ],
    );
    assert!(has(&cmds, |c| matches!(c, Command::ApplyTheme { window_id: 1, colors } if colors.tab_line == "#5b8def")));
    assert!(has(&cmds, |c| matches!(c, Command::ApplyTheme { window_id: 2, colors } if colors.tab_line == "#e8743b")));
    assert!(has(&cmds, |c| matches!(c, Command::SetActionIcon { window_id: 2, color, title } if color == "#e8743b" && title == "b")));

    let mut e = Engine::new();
    let raw = persisted_with(&[("a", "#5b8def")], json!({"tintEnabled": false, "discardAfterMinutes": 15}));
    let cmds = init(&mut e, Some(raw), vec![window(1, Some("a"), vec![with_active(tab(10, 1, Some("a")))])]);
    assert!(has(&cmds, |c| matches!(c, Command::ResetTheme { window_id: 1 })));
    assert!(!has(&cmds, |c| matches!(c, Command::ApplyTheme { .. })));
}

#[test]
fn init_is_idempotent() {
    let mut windows = vec![
        window(1, Some("a"), vec![with_active(tab(10, 1, Some("a"))), tab(20, 1, Some("b")), tab(30, 1, None), pinned(tab(5, 1, None))]),
        window(2, None, vec![with_active(tab(40, 2, Some("b"))), hidden(tab(41, 2, Some("b")))]),
    ];
    let mut e = Engine::new();
    let first = init(&mut e, Some(ab()), windows.clone());
    apply(&mut windows, &first);

    let mut e2 = Engine::new();
    let second = init(&mut e2, Some(ab()), windows);
    let structural = |c: &Command| {
        matches!(
            c,
            Command::ShowTabs { .. }
                | Command::HideTabs { .. }
                | Command::SetTabWorkspace { .. }
                | Command::CreateTab { .. }
                | Command::SetWindowWorkspace { .. }
                | Command::Persist { .. }
        )
    };
    assert!(!has(&second, structural), "{second:#?}");
}
