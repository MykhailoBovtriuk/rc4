#![cfg(target_os = "macos")]
#![allow(clippy::unwrap_used)]

use rc4_platform_macos::menu::action_for_shortcut;

#[test]
fn menu_shortcuts_map_to_the_chords_rc4_sends() {
    assert_eq!(action_for_shortcut("z", 0), Some("edit.undo"));
    assert_eq!(action_for_shortcut("Z", 1), Some("edit.redo"));
    assert_eq!(action_for_shortcut("F", 0), Some("edit.find"));
    assert_eq!(action_for_shortcut("S", 0), Some("edit.save"));
}

#[test]
fn save_as_means_the_app_saves() {
    assert_eq!(action_for_shortcut("S", 1), Some("edit.save"));
}

#[test]
fn other_modifiers_are_other_commands() {
    assert_eq!(action_for_shortcut("F", 2), None, "Option-Cmd-F");
    assert_eq!(action_for_shortcut("Z", 8), None, "no Command key");
    assert_eq!(action_for_shortcut("Q", 0), None);
}
