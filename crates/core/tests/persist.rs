mod common;
use common::*;
use serde_json::json;
use workspaces_core::persist::{load, Loaded};
use workspaces_core::protocol::Command;
use workspaces_core::Engine;

#[test]
fn load_none_is_fresh() {
    assert!(matches!(load(None), Loaded::Fresh));
}

#[test]
fn load_valid_state() {
    match load(Some(persisted(&[("a", "#5b8def")]))) {
        Loaded::Ok(p) => {
            assert_eq!(p.workspaces.len(), 1);
            assert_eq!(p.workspaces[0].color.to_hex(), "#5b8def");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn corrupt_state_is_backed_up() {
    assert!(matches!(load(Some(json!({"version":1,"workspaces":"oops"}))), Loaded::Corrupt(_)));
    let mut e = Engine::new();
    let cmds = init(&mut e, Some(json!("garbage")), vec![window(1, None, vec![with_active(tab(10, 1, None))])]);
    let b = pos(&cmds, |c| matches!(c, Command::BackupCorrupt { raw } if raw == &json!("garbage")));
    let p = pos(&cmds, |c| matches!(c, Command::Persist { .. }));
    assert!(b < p);
    assert_eq!(e.state().workspaces[0].name, "Pessoal");
}

#[test]
fn legacy_settings_with_tint_still_load() {
    // Version 0.1 stored a tintEnabled flag that no longer exists.
    let raw = json!({"version":1,"workspaces":[{"id":"a","name":"A","color":"#5b8def"}],
        "settings":{"tintEnabled":false,"discardAfterMinutes":30},"onboardingDone":true});
    match load(Some(raw)) {
        Loaded::Ok(p) => assert_eq!(p.settings.discard_after_minutes, 30),
        other => panic!("{other:?}"),
    }
}

#[test]
fn newer_version_with_known_fields_loads() {
    let raw = json!({"version":2,"workspaces":[],"settings":{"tintEnabled":true,"discardAfterMinutes":15},"onboardingDone":true,"extra":1});
    assert!(matches!(load(Some(raw)), Loaded::Ok(_)));
}

#[test]
fn empty_workspace_list_gets_a_default() {
    let mut e = Engine::new();
    let raw = json!({"version":1,"workspaces":[],"onboardingDone":true});
    let cmds = init(&mut e, Some(raw), vec![window(1, None, vec![with_active(tab(10, 1, None))])]);
    assert_eq!(e.state().workspaces.len(), 1);
    assert!(has(&cmds, |c| matches!(c, Command::Persist { .. })));
}
